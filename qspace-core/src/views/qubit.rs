//! Qubit View - The discrete quantum computing paradigm
//!
//! This view interprets the substrate as a collection of qubits (2-level systems)
//! and provides gate-based operations familiar from quantum computing.

use crate::substrate::{QuantumSubstrate, Operator};
use crate::error::{Error, Result};
use super::traits::{QuantumView, DiscreteOperations, Measurable};
use ndarray::Array2;
use num_complex::Complex64;
use std::f64::consts::{PI, FRAC_1_SQRT_2};

/// Qubit-based view of the quantum substrate
///
/// This view interprets each 2-dimensional subsystem as a qubit
/// and provides standard quantum gates as operations.
pub struct QubitView {
    substrate: QuantumSubstrate,
    num_qubits: usize,
}

/// Standard quantum gates
#[derive(Clone, Copy, Debug)]
pub enum Gate {
    // Single-qubit gates
    I,      // Identity
    X,      // Pauli X (NOT)
    Y,      // Pauli Y
    Z,      // Pauli Z
    H,      // Hadamard
    S,      // Phase (√Z)
    T,      // π/8 gate
    Rx(f64), // Rotation around X
    Ry(f64), // Rotation around Y
    Rz(f64), // Rotation around Z
    
    // Two-qubit gates
    CNOT,   // Controlled-NOT
    CZ,     // Controlled-Z
    SWAP,   // Swap
    
    // Three-qubit gates
    Toffoli, // Controlled-Controlled-NOT
}

impl QubitView {
    /// Create a new qubit view with n qubits in |0...0⟩ state
    pub fn new(num_qubits: usize) -> Result<Self> {
        use crate::substrate::{HilbertSpace, QuantumState};
        
        let hilbert = HilbertSpace::tensor_power(2, num_qubits);
        let substrate = QuantumSubstrate::new(hilbert)
            .with_state(QuantumState::vacuum(1 << num_qubits));
        
        Ok(Self {
            substrate,
            num_qubits,
        })
    }
    
    /// Number of qubits
    pub fn num_qubits(&self) -> usize {
        self.num_qubits
    }
    
    /// Apply a single-qubit gate
    pub fn apply(&mut self, gate: Gate, qubit: usize) -> Result<()> {
        if qubit >= self.num_qubits {
            return Err(Error::InvalidConfiguration(
                format!("Qubit {} out of range (have {})", qubit, self.num_qubits)
            ));
        }
        
        let gate_matrix = gate.to_matrix();
        let full_op = self.embed_single_qubit_gate(&gate_matrix, qubit);
        self.substrate.apply_operator(&full_op)
    }
    
    /// Apply a two-qubit gate
    pub fn apply2(&mut self, gate: Gate, control: usize, target: usize) -> Result<()> {
        if control >= self.num_qubits || target >= self.num_qubits {
            return Err(Error::InvalidConfiguration(
                format!("Qubit out of range")
            ));
        }
        
        let gate_matrix = gate.to_matrix_2q();
        let full_op = self.embed_two_qubit_gate(&gate_matrix, control, target);
        self.substrate.apply_operator(&full_op)
    }
    
    /// Measure a qubit in the computational basis
    pub fn measure_qubit(&mut self, qubit: usize) -> Result<u8> {
        use crate::physics::QuantumMeasurement;
        
        let dims = self.substrate.hilbert().subsystem_dims();
        let rho = self.substrate.state().to_density_matrix();
        
        let mut measurement = QuantumMeasurement::new();
        let result = measurement.measure_mode(&rho, dims, qubit);
        
        // Update substrate state
        *self.substrate.state_mut() = crate::substrate::QuantumState::mixed(result.post_state);
        
        Ok(result.outcome as u8)
    }
    
    /// Measure all qubits
    pub fn measure_all(&mut self) -> Result<Vec<u8>> {
        let mut results = Vec::with_capacity(self.num_qubits);
        for q in 0..self.num_qubits {
            results.push(self.measure_qubit(q)?);
        }
        Ok(results)
    }
    
    /// Get probability of measuring |0⟩ on a qubit
    pub fn prob_zero(&self, qubit: usize) -> f64 {
        let rho = self.substrate.state().to_density_matrix();
        let dims = self.substrate.hilbert().subsystem_dims();
        let dim = 1 << self.num_qubits;
        
        let mut prob = 0.0;
        for i in 0..dim {
            // Check if qubit is 0 in this basis state
            if (i >> qubit) & 1 == 0 {
                prob += rho[[i, i]].re;
            }
        }
        prob
    }
    
    /// Get the full state vector
    pub fn state_vector(&self) -> Vec<Complex64> {
        match self.substrate.state() {
            crate::substrate::QuantumState::Pure(p) => p.amplitudes.to_vec(),
            crate::substrate::QuantumState::Mixed(m) => {
                // For mixed states, return diagonal (probabilities would need sqrt)
                let dim = m.rho.nrows();
                (0..dim).map(|i| m.rho[[i, i]]).collect()
            }
        }
    }
    
    /// Get probabilities for all computational basis states
    pub fn probabilities(&self) -> Vec<f64> {
        match self.substrate.state() {
            crate::substrate::QuantumState::Pure(p) => {
                p.amplitudes.iter().map(|a| a.norm_sqr()).collect()
            }
            crate::substrate::QuantumState::Mixed(m) => {
                let dim = m.rho.nrows();
                (0..dim).map(|i| m.rho[[i, i]].re).collect()
            }
        }
    }
    
    /// Embed a single-qubit gate into the full Hilbert space
    fn embed_single_qubit_gate(&self, gate: &Array2<Complex64>, qubit: usize) -> Operator {
        let dim = 1 << self.num_qubits;
        let mut full = Array2::zeros((dim, dim));
        
        for i in 0..dim {
            for j in 0..dim {
                // Check if all qubits except `qubit` have same value
                let mask = !(1 << qubit);
                if (i & mask) == (j & mask) {
                    let qi = (i >> qubit) & 1;
                    let qj = (j >> qubit) & 1;
                    full[[i, j]] = gate[[qi, qj]];
                }
            }
        }
        
        Operator::new(full)
    }
    
    /// Embed a two-qubit gate into the full Hilbert space
    fn embed_two_qubit_gate(&self, gate: &Array2<Complex64>, q1: usize, q2: usize) -> Operator {
        let dim = 1 << self.num_qubits;
        let mut full = Array2::zeros((dim, dim));
        
        let (lo, hi) = if q1 < q2 { (q1, q2) } else { (q2, q1) };
        
        for i in 0..dim {
            for j in 0..dim {
                // Check if all qubits except q1, q2 have same value
                let mask = !((1 << q1) | (1 << q2));
                if (i & mask) == (j & mask) {
                    let i1 = (i >> q1) & 1;
                    let i2 = (i >> q2) & 1;
                    let j1 = (j >> q1) & 1;
                    let j2 = (j >> q2) & 1;
                    
                    // Map to 4x4 gate indices
                    let gi = i1 * 2 + i2;
                    let gj = j1 * 2 + j2;
                    full[[i, j]] = gate[[gi, gj]];
                }
            }
        }
        
        Operator::new(full)
    }
}

impl QuantumView for QubitView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        if !Self::is_compatible(&substrate) {
            return Err(Error::InvalidConfiguration(
                "Substrate not compatible with qubit view (need all dim=2)".into()
            ));
        }
        
        let num_qubits = substrate.num_subsystems();
        Ok(Self { substrate, num_qubits })
    }
    
    fn substrate(&self) -> &QuantumSubstrate {
        &self.substrate
    }
    
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate {
        &mut self.substrate
    }
    
    fn into_substrate(self) -> QuantumSubstrate {
        self.substrate
    }
    
    fn paradigm_name(&self) -> &'static str {
        "Qubit (Gate-based)"
    }
    
    fn is_compatible(substrate: &QuantumSubstrate) -> bool {
        substrate.hilbert().is_qubit_compatible()
    }
}

impl Gate {
    /// Get 2x2 matrix for single-qubit gates
    pub fn to_matrix(&self) -> Array2<Complex64> {
        let mut m = Array2::zeros((2, 2));
        let one = Complex64::new(1.0, 0.0);
        let zero = Complex64::new(0.0, 0.0);
        let i = Complex64::i();
        let sqrt2_inv = Complex64::new(FRAC_1_SQRT_2, 0.0);
        
        match self {
            Gate::I => {
                m[[0, 0]] = one;
                m[[1, 1]] = one;
            }
            Gate::X => {
                m[[0, 1]] = one;
                m[[1, 0]] = one;
            }
            Gate::Y => {
                m[[0, 1]] = -i;
                m[[1, 0]] = i;
            }
            Gate::Z => {
                m[[0, 0]] = one;
                m[[1, 1]] = -one;
            }
            Gate::H => {
                m[[0, 0]] = sqrt2_inv;
                m[[0, 1]] = sqrt2_inv;
                m[[1, 0]] = sqrt2_inv;
                m[[1, 1]] = -sqrt2_inv;
            }
            Gate::S => {
                m[[0, 0]] = one;
                m[[1, 1]] = i;
            }
            Gate::T => {
                m[[0, 0]] = one;
                m[[1, 1]] = Complex64::from_polar(1.0, PI / 4.0);
            }
            Gate::Rx(theta) => {
                let c = Complex64::new((theta / 2.0).cos(), 0.0);
                let s = Complex64::new(0.0, -(theta / 2.0).sin());
                m[[0, 0]] = c;
                m[[0, 1]] = s;
                m[[1, 0]] = s;
                m[[1, 1]] = c;
            }
            Gate::Ry(theta) => {
                let c = Complex64::new((theta / 2.0).cos(), 0.0);
                let s = Complex64::new((theta / 2.0).sin(), 0.0);
                m[[0, 0]] = c;
                m[[0, 1]] = -s;
                m[[1, 0]] = s;
                m[[1, 1]] = c;
            }
            Gate::Rz(theta) => {
                m[[0, 0]] = Complex64::from_polar(1.0, -theta / 2.0);
                m[[1, 1]] = Complex64::from_polar(1.0, theta / 2.0);
            }
            _ => {
                // Two-qubit gates return identity for single-qubit call
                m[[0, 0]] = one;
                m[[1, 1]] = one;
            }
        }
        m
    }
    
    /// Get 4x4 matrix for two-qubit gates
    pub fn to_matrix_2q(&self) -> Array2<Complex64> {
        let mut m = Array2::zeros((4, 4));
        let one = Complex64::new(1.0, 0.0);
        
        match self {
            Gate::CNOT => {
                // |00⟩→|00⟩, |01⟩→|01⟩, |10⟩→|11⟩, |11⟩→|10⟩
                m[[0, 0]] = one;
                m[[1, 1]] = one;
                m[[2, 3]] = one;
                m[[3, 2]] = one;
            }
            Gate::CZ => {
                // |00⟩→|00⟩, |01⟩→|01⟩, |10⟩→|10⟩, |11⟩→-|11⟩
                m[[0, 0]] = one;
                m[[1, 1]] = one;
                m[[2, 2]] = one;
                m[[3, 3]] = -one;
            }
            Gate::SWAP => {
                // |00⟩→|00⟩, |01⟩→|10⟩, |10⟩→|01⟩, |11⟩→|11⟩
                m[[0, 0]] = one;
                m[[1, 2]] = one;
                m[[2, 1]] = one;
                m[[3, 3]] = one;
            }
            _ => {
                // Single-qubit gates: return identity
                for i in 0..4 {
                    m[[i, i]] = one;
                }
            }
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_qubits() {
        let view = QubitView::new(3).unwrap();
        assert_eq!(view.num_qubits(), 3);
    }
    
    #[test]
    fn test_hadamard_creates_superposition() {
        let mut view = QubitView::new(1).unwrap();
        
        // Initially |0⟩, prob(0) = 1
        assert!((view.prob_zero(0) - 1.0).abs() < 1e-10);
        
        // Apply H
        view.apply(Gate::H, 0).unwrap();
        
        // Now |+⟩ = (|0⟩+|1⟩)/√2, prob(0) = 0.5
        assert!((view.prob_zero(0) - 0.5).abs() < 1e-10);
    }
    
    #[test]
    fn test_x_gate_flips() {
        let mut view = QubitView::new(1).unwrap();
        
        // Initially |0⟩
        assert!((view.prob_zero(0) - 1.0).abs() < 1e-10);
        
        // Apply X
        view.apply(Gate::X, 0).unwrap();
        
        // Now |1⟩
        assert!(view.prob_zero(0) < 1e-10);
    }
    
    #[test]
    fn test_cnot_entangles() {
        let mut view = QubitView::new(2).unwrap();
        
        // Create |+0⟩
        view.apply(Gate::H, 0).unwrap();
        
        // Apply CNOT: |+0⟩ → (|00⟩+|11⟩)/√2 (Bell state)
        view.apply2(Gate::CNOT, 0, 1).unwrap();
        
        // Both qubits should have prob(0) = 0.5
        assert!((view.prob_zero(0) - 0.5).abs() < 1e-10);
        assert!((view.prob_zero(1) - 0.5).abs() < 1e-10);
    }
}
