//! Hamiltonian - The generator of time evolution
//!
//! The Hamiltonian defines the natural dynamics of a quantum system.
//! This module is paradigm-agnostic - it works with abstract operators.

use ndarray::Array2;
use num_complex::Complex64;
use super::state::Operator;

/// A Hamiltonian - the generator of unitary time evolution
#[derive(Clone)]
pub struct Hamiltonian {
    /// The Hamiltonian operator
    operator: Operator,
    /// Whether this is time-dependent
    time_dependent: bool,
    /// Optional: function to compute H(t) for time-dependent case
    /// (stored as discrete snapshots for simplicity)
    time_snapshots: Option<Vec<(f64, Operator)>>,
}

impl Hamiltonian {
    /// Create a time-independent Hamiltonian
    pub fn new(matrix: Array2<Complex64>) -> Self {
        Self {
            operator: Operator::new(matrix),
            time_dependent: false,
            time_snapshots: None,
        }
    }
    
    /// Create from an operator
    pub fn from_operator(op: Operator) -> Self {
        Self {
            operator: op,
            time_dependent: false,
            time_snapshots: None,
        }
    }
    
    /// Create a time-dependent Hamiltonian from snapshots
    pub fn time_dependent(snapshots: Vec<(f64, Operator)>) -> Self {
        let initial = snapshots.first()
            .map(|(_, op)| op.clone())
            .unwrap_or_else(|| Operator::zero(1));
        
        Self {
            operator: initial,
            time_dependent: true,
            time_snapshots: Some(snapshots),
        }
    }
    
    /// Get the Hamiltonian operator at a given time
    pub fn at_time(&self, t: f64) -> &Operator {
        if !self.time_dependent {
            return &self.operator;
        }
        
        // For time-dependent, interpolate (simplified: nearest snapshot)
        if let Some(snapshots) = &self.time_snapshots {
            for (time, op) in snapshots.iter().rev() {
                if t >= *time {
                    return op;
                }
            }
            if let Some((_, op)) = snapshots.first() {
                return op;
            }
        }
        
        &self.operator
    }
    
    /// Get the matrix representation
    pub fn matrix(&self) -> &Array2<Complex64> {
        &self.operator.matrix
    }
    
    /// Get the operator
    pub fn operator(&self) -> &Operator {
        &self.operator
    }
    
    /// Dimension
    pub fn dimension(&self) -> usize {
        self.operator.dimension()
    }
    
    /// Check if time-dependent
    pub fn is_time_dependent(&self) -> bool {
        self.time_dependent
    }
    
    /// Add two Hamiltonians: H = H1 + H2
    pub fn add(&self, other: &Hamiltonian) -> Self {
        Self::from_operator(self.operator.add(&other.operator))
    }
    
    /// Scale Hamiltonian: H' = c * H
    pub fn scale(&self, c: f64) -> Self {
        Self::from_operator(self.operator.scale(Complex64::new(c, 0.0)))
    }
    
    /// Compute eigenvalues (simplified - returns diagonal elements for now)
    pub fn eigenvalues(&self) -> Vec<f64> {
        let n = self.dimension();
        (0..n).map(|i| self.operator.matrix[[i, i]].re).collect()
    }
    
    /// Ground state energy (minimum eigenvalue)
    pub fn ground_state_energy(&self) -> f64 {
        self.eigenvalues().into_iter()
            .min_by(|a, b| a.partial_cmp(b).unwrap())
            .unwrap_or(0.0)
    }
}

impl std::fmt::Debug for Hamiltonian {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Hamiltonian(dim={}, time_dep={})", 
               self.dimension(), self.time_dependent)
    }
}

/// Builder for common Hamiltonians
pub struct HamiltonianBuilder;

impl HamiltonianBuilder {
    /// Create a diagonal Hamiltonian from energies
    pub fn diagonal(energies: &[f64]) -> Hamiltonian {
        let n = energies.len();
        let mut matrix = Array2::zeros((n, n));
        for (i, &e) in energies.iter().enumerate() {
            matrix[[i, i]] = Complex64::new(e, 0.0);
        }
        Hamiltonian::new(matrix)
    }
    
    /// Create a simple harmonic oscillator Hamiltonian: H = ω(a†a + 1/2)
    /// In the Fock basis |n⟩, this is diagonal with E_n = ω(n + 1/2)
    pub fn harmonic_oscillator(omega: f64, n_max: usize) -> Hamiltonian {
        let energies: Vec<f64> = (0..n_max)
            .map(|n| omega * (n as f64 + 0.5))
            .collect();
        Self::diagonal(&energies)
    }
    
    /// Create a two-level system (spin-1/2) Hamiltonian: H = (ω/2)σz
    pub fn two_level(omega: f64) -> Hamiltonian {
        let mut matrix = Array2::zeros((2, 2));
        matrix[[0, 0]] = Complex64::new(omega / 2.0, 0.0);
        matrix[[1, 1]] = Complex64::new(-omega / 2.0, 0.0);
        Hamiltonian::new(matrix)
    }
    
    /// Create Jaynes-Cummings Hamiltonian (atom + cavity)
    /// H = ω_c a†a + (ω_a/2)σz + g(a†σ⁻ + aσ⁺)
    pub fn jaynes_cummings(omega_cavity: f64, omega_atom: f64, g: f64, n_max: usize) -> Hamiltonian {
        let dim = 2 * n_max; // 2 atomic states × n_max Fock states
        let mut matrix = Array2::zeros((dim, dim));
        
        for n in 0..n_max {
            // |g, n⟩ state (ground atom, n photons)
            let idx_g = n;
            // |e, n⟩ state (excited atom, n photons)
            let idx_e = n_max + n;
            
            // Diagonal: cavity + atom energies
            matrix[[idx_g, idx_g]] = Complex64::new(
                omega_cavity * n as f64 - omega_atom / 2.0, 0.0
            );
            matrix[[idx_e, idx_e]] = Complex64::new(
                omega_cavity * n as f64 + omega_atom / 2.0, 0.0
            );
            
            // Off-diagonal: coupling g(a†σ⁻ + aσ⁺)
            // |e, n⟩ ↔ |g, n+1⟩ with strength g√(n+1)
            if n + 1 < n_max {
                let coupling = Complex64::new(g * ((n + 1) as f64).sqrt(), 0.0);
                matrix[[idx_e, n + 1]] = coupling;
                matrix[[n + 1, idx_e]] = coupling;
            }
        }
        
        Hamiltonian::new(matrix)
    }
    
    /// Create Ising chain Hamiltonian: H = -J Σ σz_i σz_{i+1} - h Σ σx_i
    pub fn ising_chain(j: f64, h: f64, n_sites: usize) -> Hamiltonian {
        let dim = 1 << n_sites; // 2^n
        let mut matrix = Array2::zeros((dim, dim));
        
        for state in 0..dim {
            // Diagonal: -J Σ σz_i σz_{i+1}
            let mut zz_energy = 0.0;
            for i in 0..(n_sites - 1) {
                let si = if (state >> i) & 1 == 0 { 1.0 } else { -1.0 };
                let sj = if (state >> (i + 1)) & 1 == 0 { 1.0 } else { -1.0 };
                zz_energy += si * sj;
            }
            matrix[[state, state]] = Complex64::new(-j * zz_energy, 0.0);
            
            // Off-diagonal: -h Σ σx_i (flips each spin)
            for i in 0..n_sites {
                let flipped = state ^ (1 << i);
                matrix[[state, flipped]] += Complex64::new(-h, 0.0);
            }
        }
        
        Hamiltonian::new(matrix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_diagonal_hamiltonian() {
        let h = HamiltonianBuilder::diagonal(&[0.0, 1.0, 2.0]);
        assert_eq!(h.dimension(), 3);
        assert!((h.ground_state_energy() - 0.0).abs() < 1e-10);
    }
    
    #[test]
    fn test_harmonic_oscillator() {
        let omega = 1.0;
        let h = HamiltonianBuilder::harmonic_oscillator(omega, 5);
        
        // E_0 = ω/2
        assert!((h.ground_state_energy() - 0.5).abs() < 1e-10);
    }
    
    #[test]
    fn test_two_level() {
        let h = HamiltonianBuilder::two_level(2.0);
        assert_eq!(h.dimension(), 2);
        
        // Eigenvalues should be ±ω/2 = ±1
        let eigs = h.eigenvalues();
        assert!((eigs[0] - 1.0).abs() < 1e-10);
        assert!((eigs[1] - (-1.0)).abs() < 1e-10);
    }
}
