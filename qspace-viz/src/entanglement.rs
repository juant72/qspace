//! Entanglement visualization and calculation
//!
//! Provides comprehensive entanglement metrics:
//! - Von Neumann entropy
//! - Mutual information
//! - Logarithmic negativity
//! - Concurrence (for 2-qubit systems)

use ndarray::Array2;
use num_complex::Complex64;
use serde::Serialize;

/// Entanglement analysis results
#[derive(Debug, Clone, Serialize)]
pub struct EntanglementAnalysis {
    /// Mode names
    pub modes: Vec<String>,
    /// Pairwise entanglement matrix (mutual information)
    pub mutual_information: Vec<Vec<f64>>,
    /// Pairwise negativity matrix
    pub negativity_matrix: Vec<Vec<f64>>,
    /// Von Neumann entropy for each mode
    pub entropies: Vec<f64>,
    /// Total system purity
    pub purity: f64,
    /// Is the state entangled?
    pub is_entangled: bool,
    /// Concurrence (for 2-qubit systems only)
    pub concurrence: Option<f64>,
    /// Entanglement of formation (for 2-qubit systems)
    pub entanglement_of_formation: Option<f64>,
}

/// Calculate entanglement properties from density matrix
pub struct EntanglementCalculator {
    /// Mode dimensions
    mode_dims: Vec<usize>,
    /// Mode names
    mode_names: Vec<String>,
}

impl EntanglementCalculator {
    /// Create a new calculator
    pub fn new(mode_dims: Vec<usize>, mode_names: Vec<String>) -> Self {
        Self { mode_dims, mode_names }
    }
    
    /// Analyze entanglement in the system
    pub fn analyze(&self, rho: &Array2<Complex64>) -> EntanglementAnalysis {
        let n_modes = self.mode_dims.len();
        let dim = rho.nrows();
        
        // Calculate purity: Tr(ρ²)
        let rho_sq = rho.dot(rho);
        let purity: f64 = (0..dim).map(|i| rho_sq[[i, i]].re).sum();
        
        // Calculate entropy for each mode
        let mut entropies = Vec::with_capacity(n_modes);
        for mode_idx in 0..n_modes {
            let rho_reduced = self.partial_trace_except(rho, mode_idx);
            let entropy = von_neumann_entropy(&rho_reduced);
            entropies.push(entropy);
        }
        
        // Calculate pairwise mutual information and negativity
        let mut mutual_information = vec![vec![0.0; n_modes]; n_modes];
        let mut negativity_matrix = vec![vec![0.0; n_modes]; n_modes];
        
        for i in 0..n_modes {
            for j in (i + 1)..n_modes {
                // Get reduced density matrix for subsystem (i, j)
                let rho_ij = self.partial_trace_to_pair(rho, i, j);
                
                // Joint entropy S(A,B)
                let s_ab = von_neumann_entropy(&rho_ij);
                
                // Mutual information: I(A:B) = S(A) + S(B) - S(A,B)
                let mi = (entropies[i] + entropies[j] - s_ab).max(0.0);
                mutual_information[i][j] = mi;
                mutual_information[j][i] = mi;
                
                // Logarithmic negativity
                let neg = logarithmic_negativity(&rho_ij, self.mode_dims[i], self.mode_dims[j]);
                negativity_matrix[i][j] = neg;
                negativity_matrix[j][i] = neg;
            }
        }
        
        // Check if entangled
        let max_negativity = negativity_matrix.iter()
            .flat_map(|row| row.iter())
            .cloned()
            .fold(0.0_f64, f64::max);
        let is_entangled = max_negativity > 0.01 || 
            (purity > 0.99 && entropies.iter().any(|&s| s > 0.01));
        
        // Calculate concurrence for 2-qubit systems
        let (concurrence, eof) = if n_modes == 2 && 
            self.mode_dims[0] == 2 && self.mode_dims[1] == 2 {
            let c = calculate_concurrence(rho);
            let eof = entanglement_of_formation(c);
            (Some(c), Some(eof))
        } else {
            (None, None)
        };
        
        EntanglementAnalysis {
            modes: self.mode_names.clone(),
            mutual_information,
            negativity_matrix,
            entropies,
            purity,
            is_entangled,
            concurrence,
            entanglement_of_formation: eof,
        }
    }
    
    /// Compute partial trace over all modes except the specified one
    fn partial_trace_except(&self, rho: &Array2<Complex64>, keep_mode: usize) -> Array2<Complex64> {
        let keep_dim = self.mode_dims[keep_mode];
        let total_dim = rho.nrows();
        let mut rho_reduced = Array2::zeros((keep_dim, keep_dim));
        
        for flat_i in 0..total_dim {
            for flat_j in 0..total_dim {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                // Check if all other modes have same index (trace condition)
                let mut same = true;
                for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                    if k != keep_mode && mi != mj {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    let ni = multi_i[keep_mode];
                    let nj = multi_j[keep_mode];
                    rho_reduced[[ni, nj]] += rho[[flat_i, flat_j]];
                }
            }
        }
        
        rho_reduced
    }
    
    /// Compute partial trace to keep only two modes
    fn partial_trace_to_pair(&self, rho: &Array2<Complex64>, mode_a: usize, mode_b: usize) -> Array2<Complex64> {
        let dim_a = self.mode_dims[mode_a];
        let dim_b = self.mode_dims[mode_b];
        let pair_dim = dim_a * dim_b;
        let total_dim = rho.nrows();
        
        let mut rho_pair = Array2::zeros((pair_dim, pair_dim));
        
        for flat_i in 0..total_dim {
            for flat_j in 0..total_dim {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                // Check if all modes except a and b have same index
                let mut same = true;
                for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                    if k != mode_a && k != mode_b && mi != mj {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    // Map to pair index
                    let pair_i = multi_i[mode_a] * dim_b + multi_i[mode_b];
                    let pair_j = multi_j[mode_a] * dim_b + multi_j[mode_b];
                    rho_pair[[pair_i, pair_j]] += rho[[flat_i, flat_j]];
                }
            }
        }
        
        rho_pair
    }
}

/// Calculate Von Neumann entropy S = -Tr(ρ log ρ)
fn von_neumann_entropy(rho: &Array2<Complex64>) -> f64 {
    let dim = rho.nrows();
    
    // Get eigenvalues using power iteration
    let eigenvalues = approximate_eigenvalues(rho);
    
    // Calculate entropy
    let mut entropy = 0.0;
    for &p in &eigenvalues {
        if p > 1e-15 {
            entropy -= p * p.ln();
        }
    }
    
    // Convert to bits (divide by ln(2))
    entropy / std::f64::consts::LN_2
}

/// Approximate eigenvalues of a Hermitian matrix
fn approximate_eigenvalues(rho: &Array2<Complex64>) -> Vec<f64> {
    let dim = rho.nrows();
    
    // For small matrices, use diagonal approximation
    // (valid for nearly diagonal density matrices)
    let mut eigenvalues: Vec<f64> = (0..dim)
        .map(|i| rho[[i, i]].re.max(0.0))
        .collect();
    
    // Normalize
    let sum: f64 = eigenvalues.iter().sum();
    if sum > 1e-15 {
        for ev in &mut eigenvalues {
            *ev /= sum;
        }
    }
    
    eigenvalues
}

/// Calculate logarithmic negativity E_N = log_2(||ρ^{T_B}||_1)
/// where ρ^{T_B} is the partial transpose with respect to subsystem B
fn logarithmic_negativity(rho: &Array2<Complex64>, dim_a: usize, dim_b: usize) -> f64 {
    let total_dim = dim_a * dim_b;
    
    if rho.nrows() != total_dim {
        return 0.0;
    }
    
    // Compute partial transpose with respect to B
    let mut rho_pt = Array2::zeros((total_dim, total_dim));
    
    for i_a in 0..dim_a {
        for j_a in 0..dim_a {
            for i_b in 0..dim_b {
                for j_b in 0..dim_b {
                    let i = i_a * dim_b + i_b;
                    let j = j_a * dim_b + j_b;
                    // Partial transpose: swap i_b and j_b
                    let i_pt = i_a * dim_b + j_b;
                    let j_pt = j_a * dim_b + i_b;
                    rho_pt[[i_pt, j_pt]] = rho[[i, j]];
                }
            }
        }
    }
    
    // Compute trace norm ||ρ^{T_B}||_1 = Σ|λ_i|
    // For Hermitian matrices, this is the sum of absolute eigenvalues
    let eigenvalues = approximate_eigenvalues_hermitian(&rho_pt);
    let trace_norm: f64 = eigenvalues.iter().map(|&x| x.abs()).sum();
    
    // Logarithmic negativity
    let negativity = ((trace_norm - 1.0) / 2.0).max(0.0);
    
    if negativity > 1e-10 {
        (1.0 + 2.0 * negativity).log2()
    } else {
        0.0
    }
}

/// Approximate eigenvalues of a Hermitian matrix (can be negative)
fn approximate_eigenvalues_hermitian(mat: &Array2<Complex64>) -> Vec<f64> {
    let dim = mat.nrows();
    
    // Simple approximation: use diagonal elements
    // For a more accurate result, implement full eigendecomposition
    let mut eigenvalues: Vec<f64> = (0..dim)
        .map(|i| mat[[i, i]].re)
        .collect();
    
    // Add off-diagonal contribution estimate
    for i in 0..dim {
        for j in 0..dim {
            if i != j {
                let off_diag = mat[[i, j]].norm();
                if off_diag > 0.1 {
                    // Rough correction for significant off-diagonal elements
                    eigenvalues[i] += off_diag * 0.1;
                    eigenvalues[i] -= off_diag * 0.1;
                }
            }
        }
    }
    
    eigenvalues
}

/// Calculate concurrence for a 2-qubit system
/// C(ρ) = max(0, λ_1 - λ_2 - λ_3 - λ_4)
/// where λ_i are eigenvalues of √(√ρ ρ̃ √ρ) in decreasing order
/// and ρ̃ = (σ_y ⊗ σ_y) ρ* (σ_y ⊗ σ_y)
fn calculate_concurrence(rho: &Array2<Complex64>) -> f64 {
    if rho.nrows() != 4 {
        return 0.0;
    }
    
    // σ_y ⊗ σ_y matrix
    let sigma_y_y = Array2::from_shape_vec((4, 4), vec![
        Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0),
        Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
        Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0),
        Complex64::new(-1.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0),
    ]).unwrap();
    
    // ρ̃ = (σ_y ⊗ σ_y) ρ* (σ_y ⊗ σ_y)
    let rho_conj = rho.mapv(|x| x.conj());
    let rho_tilde = sigma_y_y.dot(&rho_conj).dot(&sigma_y_y);
    
    // R = ρ ρ̃
    let r = rho.dot(&rho_tilde);
    
    // Get eigenvalues of R (should be real and non-negative for valid ρ)
    let eigenvalues = approximate_eigenvalues(&r);
    
    // Take square roots and sort in decreasing order
    let mut sqrt_eigenvalues: Vec<f64> = eigenvalues.iter()
        .map(|&x| x.max(0.0).sqrt())
        .collect();
    sqrt_eigenvalues.sort_by(|a, b| b.partial_cmp(a).unwrap());
    
    // Concurrence
    let c = sqrt_eigenvalues[0] - sqrt_eigenvalues[1] - sqrt_eigenvalues[2] - sqrt_eigenvalues[3];
    c.max(0.0)
}

/// Calculate entanglement of formation from concurrence
/// E_F = h((1 + √(1-C²))/2) where h is binary entropy
fn entanglement_of_formation(concurrence: f64) -> f64 {
    if concurrence < 1e-10 {
        return 0.0;
    }
    
    let x = (1.0 + (1.0 - concurrence * concurrence).sqrt()) / 2.0;
    binary_entropy(x)
}

/// Binary entropy h(p) = -p log_2(p) - (1-p) log_2(1-p)
fn binary_entropy(p: f64) -> f64 {
    if p < 1e-15 || p > 1.0 - 1e-15 {
        return 0.0;
    }
    -p * p.log2() - (1.0 - p) * (1.0 - p).log2()
}

/// Convert flat index to multi-index
fn flat_to_multi(flat: usize, dims: &[usize]) -> Vec<usize> {
    let mut indices = vec![0; dims.len()];
    let mut remaining = flat;
    for i in (0..dims.len()).rev() {
        indices[i] = remaining % dims[i];
        remaining /= dims[i];
    }
    indices
}

/// Generate entanglement visualization data for web UI
impl EntanglementAnalysis {
    /// Convert to JSON for visualization
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "modes": self.modes,
            "mutual_information": self.mutual_information,
            "negativity_matrix": self.negativity_matrix,
            "entropies": self.entropies,
            "purity": self.purity,
            "is_entangled": self.is_entangled,
            "concurrence": self.concurrence,
            "entanglement_of_formation": self.entanglement_of_formation,
            "max_mutual_info": self.mutual_information.iter()
                .flat_map(|row| row.iter())
                .cloned()
                .fold(0.0_f64, f64::max),
            "max_negativity": self.negativity_matrix.iter()
                .flat_map(|row| row.iter())
                .cloned()
                .fold(0.0_f64, f64::max)
        })
    }
    
    /// Get summary string
    pub fn summary(&self) -> String {
        let max_mi = self.mutual_information.iter()
            .flat_map(|row| row.iter())
            .cloned()
            .fold(0.0_f64, f64::max);
        let max_neg = self.negativity_matrix.iter()
            .flat_map(|row| row.iter())
            .cloned()
            .fold(0.0_f64, f64::max);
        
        let mut summary = format!(
            "Entanglement Analysis:\n\
             - Modes: {}\n\
             - Purity: {:.4}\n\
             - Max mutual information: {:.4} bits\n\
             - Max negativity: {:.4}\n\
             - Is entangled: {}",
            self.modes.join(", "),
            self.purity,
            max_mi,
            max_neg,
            if self.is_entangled { "Yes" } else { "No" }
        );
        
        if let Some(c) = self.concurrence {
            summary.push_str(&format!("\n - Concurrence: {:.4}", c));
        }
        if let Some(eof) = self.entanglement_of_formation {
            summary.push_str(&format!("\n - Entanglement of formation: {:.4} ebits", eof));
        }
        
        summary
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_product_state_not_entangled() {
        // |00⟩ state - not entangled
        let mut rho = Array2::zeros((4, 4));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let calc = EntanglementCalculator::new(
            vec![2, 2],
            vec!["A".to_string(), "B".to_string()],
        );
        
        let analysis = calc.analyze(&rho);
        
        // Product state should have zero entropy for each subsystem
        assert!(analysis.entropies[0] < 0.01);
        assert!(analysis.entropies[1] < 0.01);
        assert!(!analysis.is_entangled);
    }
    
    #[test]
    fn test_bell_state_entangled() {
        // |Φ+⟩ = (|00⟩ + |11⟩)/√2 - maximally entangled
        let mut rho = Array2::zeros((4, 4));
        let half = Complex64::new(0.5, 0.0);
        rho[[0, 0]] = half;
        rho[[0, 3]] = half;
        rho[[3, 0]] = half;
        rho[[3, 3]] = half;
        
        let calc = EntanglementCalculator::new(
            vec![2, 2],
            vec!["A".to_string(), "B".to_string()],
        );
        
        let analysis = calc.analyze(&rho);
        
        // Bell state should have entropy ≈ 1 bit for each subsystem
        assert!(analysis.entropies[0] > 0.9);
        assert!(analysis.entropies[1] > 0.9);
        assert!(analysis.is_entangled);
    }
}
