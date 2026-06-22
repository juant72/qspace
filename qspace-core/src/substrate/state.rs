//! Quantum State - The state of a quantum system
//!
//! States can be pure (|ψ⟩) or mixed (ρ).
//! This module is paradigm-agnostic - it doesn't know about qubits or any specific basis.

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use crate::error::{Error, Result};

/// A quantum state - either pure or mixed
#[derive(Clone)]
pub enum QuantumState {
    /// Pure state: |ψ⟩
    Pure(PureState),
    /// Mixed state: ρ
    Mixed(MixedState),
}

/// A pure quantum state |ψ⟩
#[derive(Clone)]
pub struct PureState {
    /// State vector
    pub amplitudes: Array1<Complex64>,
}

/// A mixed quantum state ρ (density matrix)
#[derive(Clone)]
pub struct MixedState {
    /// Density matrix
    pub rho: Array2<Complex64>,
}

/// An operator acting on the Hilbert space
#[derive(Clone)]
pub struct Operator {
    /// Matrix representation
    pub matrix: Array2<Complex64>,
    /// Optional name/label
    pub name: Option<String>,
}

impl QuantumState {
    /// Create vacuum/ground state |0⟩ (first basis state)
    pub fn vacuum(dim: usize) -> Self {
        let mut amplitudes = Array1::zeros(dim);
        amplitudes[0] = Complex64::new(1.0, 0.0);
        Self::Pure(PureState { amplitudes })
    }
    
    /// Create a pure state from amplitudes
    pub fn pure(amplitudes: Array1<Complex64>) -> Self {
        Self::Pure(PureState { amplitudes })
    }
    
    /// Create a mixed state from density matrix
    pub fn mixed(rho: Array2<Complex64>) -> Self {
        Self::Mixed(MixedState { rho })
    }
    
    /// Create maximally mixed state ρ = I/d
    pub fn maximally_mixed(dim: usize) -> Self {
        let mut rho = Array2::zeros((dim, dim));
        let val = Complex64::new(1.0 / dim as f64, 0.0);
        for i in 0..dim {
            rho[[i, i]] = val;
        }
        Self::Mixed(MixedState { rho })
    }
    
    /// Get dimension
    pub fn dimension(&self) -> usize {
        match self {
            Self::Pure(p) => p.amplitudes.len(),
            Self::Mixed(m) => m.rho.nrows(),
        }
    }
    
    /// Check if state is pure
    pub fn is_pure(&self) -> bool {
        matches!(self, Self::Pure(_))
    }
    
    /// Convert to density matrix representation
    pub fn to_density_matrix(&self) -> Array2<Complex64> {
        match self {
            Self::Pure(p) => {
                let n = p.amplitudes.len();
                let mut rho = Array2::zeros((n, n));
                for i in 0..n {
                    for j in 0..n {
                        rho[[i, j]] = p.amplitudes[i] * p.amplitudes[j].conj();
                    }
                }
                rho
            }
            Self::Mixed(m) => m.rho.clone(),
        }
    }
    
    /// Get density matrix reference (converts if pure)
    pub fn density_matrix(&self) -> MixedState {
        MixedState {
            rho: self.to_density_matrix()
        }
    }
    
    /// Compute purity Tr(ρ²)
    pub fn purity(&self) -> f64 {
        let rho = self.to_density_matrix();
        let rho_sq = rho.dot(&rho);
        (0..rho.nrows()).map(|i| rho_sq[[i, i]].re).sum()
    }
    
    /// Compute von Neumann entropy S = -Tr(ρ log ρ)
    pub fn entropy(&self) -> f64 {
        let rho = self.to_density_matrix();
        let n = rho.nrows();
        
        // Approximate eigenvalues (simplified)
        let mut entropy = 0.0;
        for i in 0..n {
            let p = rho[[i, i]].re;
            if p > 1e-15 {
                entropy -= p * p.ln();
            }
        }
        entropy
    }
    
    /// Apply an operator: |ψ'⟩ = O|ψ⟩ or ρ' = OρO†
    pub fn apply_operator(&self, op: &Operator) -> Result<Self> {
        match self {
            Self::Pure(p) => {
                let new_amplitudes = op.matrix.dot(&p.amplitudes);
                Ok(Self::Pure(PureState { amplitudes: new_amplitudes }))
            }
            Self::Mixed(m) => {
                let op_dag = op.matrix.t().mapv(|x| x.conj());
                let new_rho = op.matrix.dot(&m.rho).dot(&op_dag);
                Ok(Self::Mixed(MixedState { rho: new_rho }))
            }
        }
    }
    
    /// Compute expectation value Tr(O ρ) or ⟨ψ|O|ψ⟩
    pub fn expectation(&self, op: &Operator) -> f64 {
        match self {
            Self::Pure(p) => {
                let op_psi = op.matrix.dot(&p.amplitudes);
                p.amplitudes.iter()
                    .zip(op_psi.iter())
                    .map(|(a, b)| (a.conj() * b).re)
                    .sum()
            }
            Self::Mixed(m) => {
                let op_rho = op.matrix.dot(&m.rho);
                (0..m.rho.nrows()).map(|i| op_rho[[i, i]].re).sum()
            }
        }
    }
    
    /// Normalize the state
    pub fn normalize(&mut self) {
        match self {
            Self::Pure(p) => {
                let norm: f64 = p.amplitudes.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
                if norm > 1e-15 {
                    p.amplitudes.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
                }
            }
            Self::Mixed(m) => {
                let trace: Complex64 = (0..m.rho.nrows()).map(|i| m.rho[[i, i]]).sum();
                if trace.norm() > 1e-15 {
                    m.rho.mapv_inplace(|x| x / trace);
                }
            }
        }
    }
}

impl Operator {
    /// Create an operator from a matrix
    pub fn new(matrix: Array2<Complex64>) -> Self {
        Self { matrix, name: None }
    }
    
    /// Create with a name
    pub fn named(matrix: Array2<Complex64>, name: &str) -> Self {
        Self { matrix, name: Some(name.to_string()) }
    }
    
    /// Create identity operator
    pub fn identity(dim: usize) -> Self {
        let mut matrix = Array2::zeros((dim, dim));
        for i in 0..dim {
            matrix[[i, i]] = Complex64::new(1.0, 0.0);
        }
        Self::named(matrix, "I")
    }
    
    /// Create zero operator
    pub fn zero(dim: usize) -> Self {
        Self::named(Array2::zeros((dim, dim)), "0")
    }
    
    /// Dimension
    pub fn dimension(&self) -> usize {
        self.matrix.nrows()
    }
    
    /// Hermitian conjugate O†
    pub fn dagger(&self) -> Self {
        Self {
            matrix: self.matrix.t().mapv(|x| x.conj()),
            name: self.name.as_ref().map(|n| format!("{}†", n)),
        }
    }
    
    /// Check if Hermitian (O = O†)
    pub fn is_hermitian(&self) -> bool {
        let dag = self.dagger();
        let diff = &self.matrix - &dag.matrix;
        diff.iter().all(|x| x.norm() < 1e-10)
    }
    
    /// Check if unitary (O†O = I)
    pub fn is_unitary(&self) -> bool {
        let dag = self.dagger();
        let product = dag.matrix.dot(&self.matrix);
        let n = self.dimension();
        
        for i in 0..n {
            for j in 0..n {
                let expected = if i == j { 1.0 } else { 0.0 };
                if (product[[i, j]].re - expected).abs() > 1e-10 || product[[i, j]].im.abs() > 1e-10 {
                    return false;
                }
            }
        }
        true
    }
    
    /// Trace
    pub fn trace(&self) -> Complex64 {
        (0..self.dimension()).map(|i| self.matrix[[i, i]]).sum()
    }
    
    /// Operator addition
    pub fn add(&self, other: &Operator) -> Self {
        Self::new(&self.matrix + &other.matrix)
    }
    
    /// Operator multiplication
    pub fn mul(&self, other: &Operator) -> Self {
        Self::new(self.matrix.dot(&other.matrix))
    }
    
    /// Scalar multiplication
    pub fn scale(&self, c: Complex64) -> Self {
        Self::new(self.matrix.mapv(|x| x * c))
    }
    
    /// Commutator [A, B] = AB - BA
    pub fn commutator(&self, other: &Operator) -> Self {
        let ab = self.mul(other);
        let ba = other.mul(self);
        Self::new(&ab.matrix - &ba.matrix)
    }
    
    /// Anticommutator {A, B} = AB + BA
    pub fn anticommutator(&self, other: &Operator) -> Self {
        let ab = self.mul(other);
        let ba = other.mul(self);
        Self::new(&ab.matrix + &ba.matrix)
    }
}

impl std::fmt::Debug for QuantumState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pure(p) => write!(f, "PureState(dim={})", p.amplitudes.len()),
            Self::Mixed(m) => write!(f, "MixedState(dim={})", m.rho.nrows()),
        }
    }
}

impl std::fmt::Debug for Operator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(name) = &self.name {
            write!(f, "Operator({}, dim={})", name, self.dimension())
        } else {
            write!(f, "Operator(dim={})", self.dimension())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vacuum_state() {
        let state = QuantumState::vacuum(4);
        assert!(state.is_pure());
        assert_eq!(state.dimension(), 4);
        assert!((state.purity() - 1.0).abs() < 1e-10);
    }
    
    #[test]
    fn test_maximally_mixed() {
        let state = QuantumState::maximally_mixed(4);
        assert!(!state.is_pure());
        assert!((state.purity() - 0.25).abs() < 1e-10); // 1/d for d=4
    }
    
    #[test]
    fn test_identity_operator() {
        let id = Operator::identity(3);
        assert!(id.is_hermitian());
        assert!(id.is_unitary());
        assert!((id.trace().re - 3.0).abs() < 1e-10);
    }
    
    #[test]
    fn test_expectation_value() {
        let state = QuantumState::vacuum(2);
        
        // Create σz = diag(1, -1)
        let mut sz = Array2::zeros((2, 2));
        sz[[0, 0]] = Complex64::new(1.0, 0.0);
        sz[[1, 1]] = Complex64::new(-1.0, 0.0);
        let sigma_z = Operator::named(sz, "σz");
        
        // ⟨0|σz|0⟩ = 1
        let exp = state.expectation(&sigma_z);
        assert!((exp - 1.0).abs() < 1e-10);
    }
}
