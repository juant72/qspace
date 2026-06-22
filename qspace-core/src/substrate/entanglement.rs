//! Entanglement - Quantum correlations between subsystems
//!
//! Entanglement is a fundamental property of quantum states,
//! not derived from any particular paradigm.

use ndarray::Array2;
use num_complex::Complex64;
use super::state::QuantumState;
use super::hilbert::HilbertSpace;

/// Structure describing entanglement in a quantum state
#[derive(Clone, Debug)]
pub struct EntanglementStructure {
    /// Von Neumann entropy of each subsystem
    pub subsystem_entropies: Vec<f64>,
    /// Mutual information between pairs I(A:B)
    pub mutual_information: Vec<Vec<f64>>,
    /// Total entanglement (sum of bipartite entropies)
    pub total_entanglement: f64,
    /// Whether state is separable (product state)
    pub is_separable: bool,
}

/// A bipartition of the Hilbert space
#[derive(Clone, Debug)]
pub struct Bipartition {
    /// Indices of subsystems in partition A
    pub a: Vec<usize>,
    /// Indices of subsystems in partition B
    pub b: Vec<usize>,
}

impl EntanglementStructure {
    /// Compute entanglement structure for a state
    pub fn compute(state: &QuantumState, hilbert: &HilbertSpace) -> Self {
        let rho = state.to_density_matrix();
        let n = hilbert.num_subsystems();
        let dims = hilbert.subsystem_dims();
        
        // Compute entropy of each subsystem
        let mut subsystem_entropies = Vec::with_capacity(n);
        for i in 0..n {
            let rho_i = partial_trace_except(&rho, dims, i);
            let entropy = von_neumann_entropy(&rho_i);
            subsystem_entropies.push(entropy);
        }
        
        // Compute mutual information matrix
        let mut mutual_information = vec![vec![0.0; n]; n];
        for i in 0..n {
            for j in (i + 1)..n {
                // I(A:B) = S(A) + S(B) - S(AB)
                let rho_ij = partial_trace_to_pair(&rho, dims, i, j);
                let s_ij = von_neumann_entropy(&rho_ij);
                let mi = subsystem_entropies[i] + subsystem_entropies[j] - s_ij;
                mutual_information[i][j] = mi.max(0.0);
                mutual_information[j][i] = mi.max(0.0);
            }
        }
        
        // Total entanglement
        let total_entanglement: f64 = subsystem_entropies.iter().sum();
        
        // Check if separable (all entropies near zero for pure state)
        let is_separable = if state.is_pure() {
            subsystem_entropies.iter().all(|&s| s < 1e-6)
        } else {
            false // Mixed states need more sophisticated check
        };
        
        Self {
            subsystem_entropies,
            mutual_information,
            total_entanglement,
            is_separable,
        }
    }
    
    /// Get entanglement entropy for a bipartition
    pub fn bipartite_entropy(&self, bipartition: &Bipartition) -> f64 {
        // Sum of entropies of subsystems in partition A
        bipartition.a.iter()
            .map(|&i| self.subsystem_entropies.get(i).copied().unwrap_or(0.0))
            .sum()
    }
    
    /// Get mutual information between two subsystems
    pub fn mutual_info(&self, i: usize, j: usize) -> f64 {
        self.mutual_information.get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0.0)
    }
}

impl Bipartition {
    /// Create a bipartition
    pub fn new(a: Vec<usize>, b: Vec<usize>) -> Self {
        Self { a, b }
    }
    
    /// Create bipartition splitting at index k: A = [0..k), B = [k..n)
    pub fn split_at(n: usize, k: usize) -> Self {
        Self {
            a: (0..k).collect(),
            b: (k..n).collect(),
        }
    }
}

/// Compute von Neumann entropy S = -Tr(ρ log ρ)
fn von_neumann_entropy(rho: &Array2<Complex64>) -> f64 {
    let n = rho.nrows();
    
    // Compute eigenvalues (simplified: use diagonal approximation)
    // For accurate results, would need full diagonalization
    let eigenvalues: Vec<f64> = (0..n)
        .map(|i| rho[[i, i]].re.max(0.0))
        .collect();
    
    let mut entropy = 0.0;
    for &p in &eigenvalues {
        if p > 1e-15 {
            entropy -= p * p.ln();
        }
    }
    
    entropy.max(0.0)
}

/// Partial trace: keep only subsystem `keep`, trace out all others
fn partial_trace_except(
    rho: &Array2<Complex64>,
    dims: &[usize],
    keep: usize,
) -> Array2<Complex64> {
    let keep_dim = dims[keep];
    let total_dim: usize = dims.iter().product();
    let mut rho_reduced = Array2::zeros((keep_dim, keep_dim));
    
    for flat_i in 0..total_dim {
        for flat_j in 0..total_dim {
            let multi_i = flat_to_multi(flat_i, dims);
            let multi_j = flat_to_multi(flat_j, dims);
            
            // Check if all other indices match (trace condition)
            let mut same = true;
            for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                if k != keep && mi != mj {
                    same = false;
                    break;
                }
            }
            
            if same {
                let ni = multi_i[keep];
                let nj = multi_j[keep];
                rho_reduced[[ni, nj]] += rho[[flat_i, flat_j]];
            }
        }
    }
    
    rho_reduced
}

/// Partial trace: keep only subsystems i and j
fn partial_trace_to_pair(
    rho: &Array2<Complex64>,
    dims: &[usize],
    keep_i: usize,
    keep_j: usize,
) -> Array2<Complex64> {
    let dim_i = dims[keep_i];
    let dim_j = dims[keep_j];
    let pair_dim = dim_i * dim_j;
    let total_dim: usize = dims.iter().product();
    
    let mut rho_pair = Array2::zeros((pair_dim, pair_dim));
    
    for flat_a in 0..total_dim {
        for flat_b in 0..total_dim {
            let multi_a = flat_to_multi(flat_a, dims);
            let multi_b = flat_to_multi(flat_b, dims);
            
            // Check if all other indices match
            let mut same = true;
            for (k, (&ma, &mb)) in multi_a.iter().zip(multi_b.iter()).enumerate() {
                if k != keep_i && k != keep_j && ma != mb {
                    same = false;
                    break;
                }
            }
            
            if same {
                let pair_idx_a = multi_a[keep_i] * dim_j + multi_a[keep_j];
                let pair_idx_b = multi_b[keep_i] * dim_j + multi_b[keep_j];
                rho_pair[[pair_idx_a, pair_idx_b]] += rho[[flat_a, flat_b]];
            }
        }
    }
    
    rho_pair
}

fn flat_to_multi(flat: usize, dims: &[usize]) -> Vec<usize> {
    let mut indices = vec![0; dims.len()];
    let mut remaining = flat;
    for i in (0..dims.len()).rev() {
        indices[i] = remaining % dims[i];
        remaining /= dims[i];
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_product_state_is_separable() {
        // |00⟩ is a product state
        let state = QuantumState::vacuum(4); // 2x2 system
        let hilbert = HilbertSpace::new(&[2, 2]);
        
        let ent = EntanglementStructure::compute(&state, &hilbert);
        
        // Product state should have zero entanglement
        assert!(ent.subsystem_entropies[0] < 1e-6);
        assert!(ent.subsystem_entropies[1] < 1e-6);
        assert!(ent.is_separable);
    }
    
    #[test]
    fn test_bell_state_is_entangled() {
        // |Φ+⟩ = (|00⟩ + |11⟩)/√2
        let mut rho = Array2::zeros((4, 4));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[0, 3]] = Complex64::new(0.5, 0.0);
        rho[[3, 0]] = Complex64::new(0.5, 0.0);
        rho[[3, 3]] = Complex64::new(0.5, 0.0);
        
        let state = QuantumState::mixed(rho);
        let hilbert = HilbertSpace::new(&[2, 2]);
        
        let ent = EntanglementStructure::compute(&state, &hilbert);
        
        // Bell state should have non-zero entanglement
        assert!(ent.subsystem_entropies[0] > 0.1);
        assert!(!ent.is_separable);
    }
}
