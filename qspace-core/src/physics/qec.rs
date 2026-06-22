//! Quantum Error Correction (QEC)
//!
//! Implements basic quantum error correction codes:
//! - Repetition code (bit-flip and phase-flip)
//! - Surface code (topological)

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::collections::HashMap;

/// QEC code type
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QECCodeType {
    /// Bit-flip repetition code
    BitFlipRepetition,
    /// Phase-flip repetition code
    PhaseFlipRepetition,
    /// Shor's 9-qubit code
    Shor9,
    /// Steane's 7-qubit code
    Steane7,
    /// Surface code
    Surface,
}

/// Repetition code for bit-flip errors
#[derive(Clone, Debug)]
pub struct RepetitionCode {
    /// Number of physical qubits per logical qubit
    pub distance: usize,
    /// Code type (bit-flip or phase-flip)
    pub code_type: RepetitionCodeType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepetitionCodeType {
    BitFlip,
    PhaseFlip,
}

impl RepetitionCode {
    /// Create new repetition code
    pub fn new(distance: usize, code_type: RepetitionCodeType) -> Self {
        assert!(distance >= 3 && distance % 2 == 1, "Distance must be odd >= 3");
        Self { distance, code_type }
    }

    /// Encode a logical qubit into physical qubits
    /// |0⟩_L → |00...0⟩, |1⟩_L → |11...1⟩
    pub fn encode(&self, logical_state: &Array1<Complex64>) -> Array1<Complex64> {
        let n = self.distance;
        let dim = 1 << n; // 2^n
        let mut encoded = Array1::zeros(dim);

        // |0⟩_L = |00...0⟩ (index 0)
        // |1⟩_L = |11...1⟩ (index 2^n - 1)
        encoded[0] = logical_state[0];
        encoded[dim - 1] = logical_state[1];

        if self.code_type == RepetitionCodeType::PhaseFlip {
            // For phase-flip code, apply Hadamard to each qubit
            encoded = self.apply_hadamard_all(&encoded);
        }

        encoded
    }

    /// Decode physical qubits back to logical qubit
    pub fn decode(&self, physical_state: &Array1<Complex64>) -> Array1<Complex64> {
        let mut state = physical_state.clone();
        
        if self.code_type == RepetitionCodeType::PhaseFlip {
            state = self.apply_hadamard_all(&state);
        }

        // Measure syndromes and correct
        let corrected = self.correct_errors(&state);
        
        // Extract logical state
        let n = self.distance;
        let dim = 1 << n;
        let mut logical = Array1::zeros(2);
        logical[0] = corrected[0];
        logical[1] = corrected[dim - 1];
        
        // Normalize
        let norm: f64 = logical.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm > 1e-15 {
            logical.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        }
        
        logical
    }

    /// Measure syndrome (parity checks)
    pub fn measure_syndrome(&self, state: &Array1<Complex64>) -> Vec<u8> {
        let n = self.distance;
        let mut syndromes = vec![0u8; n - 1];
        
        // Syndrome i checks parity of qubits i and i+1
        for i in 0..n - 1 {
            let mut parity_0 = 0.0;
            let mut parity_1 = 0.0;
            
            for (idx, amp) in state.iter().enumerate() {
                let bit_i = (idx >> i) & 1;
                let bit_i1 = (idx >> (i + 1)) & 1;
                let parity = bit_i ^ bit_i1;
                
                if parity == 0 {
                    parity_0 += amp.norm_sqr();
                } else {
                    parity_1 += amp.norm_sqr();
                }
            }
            
            syndromes[i] = if parity_1 > parity_0 { 1 } else { 0 };
        }
        
        syndromes
    }

    /// Correct errors based on syndrome
    fn correct_errors(&self, state: &Array1<Complex64>) -> Array1<Complex64> {
        let syndromes = self.measure_syndrome(state);
        
        // Find error location from syndrome pattern
        let error_location = self.decode_syndrome(&syndromes);
        
        if let Some(loc) = error_location {
            // Apply X gate to correct bit-flip
            self.apply_x_gate(state, loc)
        } else {
            state.clone()
        }
    }

    /// Decode syndrome to find error location
    fn decode_syndrome(&self, syndromes: &[u8]) -> Option<usize> {
        // For repetition code: syndrome pattern indicates error location
        // 10...0 → error on qubit 0
        // 11...0 → error on qubit 1
        // 01...0 → error on qubit 1
        // etc.
        
        let n = syndromes.len();
        
        // Find first and last non-zero syndrome
        let first_one = syndromes.iter().position(|&s| s == 1);
        let last_one = syndromes.iter().rposition(|&s| s == 1);
        
        match (first_one, last_one) {
            (None, None) => None, // No error
            (Some(f), Some(l)) if f == l => {
                // Single syndrome triggered
                if f == 0 && syndromes.get(1).copied() != Some(1) {
                    Some(0) // Error on first qubit
                } else {
                    Some(f + 1) // Error between qubits f and f+1
                }
            }
            (Some(f), Some(l)) => {
                // Multiple syndromes - error in the middle
                Some((f + l + 1) / 2)
            }
            _ => None,
        }
    }

    fn apply_x_gate(&self, state: &Array1<Complex64>, qubit: usize) -> Array1<Complex64> {
        let n = state.len();
        let mut result = Array1::zeros(n);
        
        for i in 0..n {
            let flipped = i ^ (1 << qubit);
            result[flipped] = state[i];
        }
        
        result
    }

    fn apply_hadamard_all(&self, state: &Array1<Complex64>) -> Array1<Complex64> {
        let n = self.distance;
        let dim = state.len();
        let mut result = state.clone();
        
        let h_factor = 1.0 / (2.0_f64).sqrt();
        
        for qubit in 0..n {
            let mut new_result = Array1::zeros(dim);
            for i in 0..dim {
                let bit = (i >> qubit) & 1;
                let i_flipped = i ^ (1 << qubit);
                
                if bit == 0 {
                    new_result[i] += result[i] * Complex64::new(h_factor, 0.0);
                    new_result[i_flipped] += result[i] * Complex64::new(h_factor, 0.0);
                } else {
                    new_result[i] += result[i] * Complex64::new(h_factor, 0.0);
                    new_result[i_flipped] -= result[i] * Complex64::new(h_factor, 0.0);
                }
            }
            result = new_result;
        }
        
        result
    }
}

/// Surface code for topological error correction
#[derive(Clone, Debug)]
pub struct SurfaceCode {
    /// Code distance (determines error correction capability)
    pub distance: usize,
    /// Number of data qubits
    pub n_data: usize,
    /// Number of X-type stabilizers
    pub n_x_stabilizers: usize,
    /// Number of Z-type stabilizers  
    pub n_z_stabilizers: usize,
}

impl SurfaceCode {
    /// Create new surface code with given distance
    pub fn new(distance: usize) -> Self {
        assert!(distance >= 3, "Distance must be >= 3");
        
        // For distance d surface code:
        // - d² data qubits
        // - (d²-1)/2 X stabilizers
        // - (d²-1)/2 Z stabilizers
        let n_data = distance * distance;
        let n_stabilizers = (n_data - 1) / 2;
        
        Self {
            distance,
            n_data,
            n_x_stabilizers: n_stabilizers,
            n_z_stabilizers: n_stabilizers,
        }
    }

    /// Get total number of physical qubits (data + ancilla)
    pub fn total_qubits(&self) -> usize {
        self.n_data + self.n_x_stabilizers + self.n_z_stabilizers
    }

    /// Get stabilizer generators
    pub fn stabilizers(&self) -> (Vec<Stabilizer>, Vec<Stabilizer>) {
        let d = self.distance;
        let mut x_stabilizers = Vec::new();
        let mut z_stabilizers = Vec::new();

        // X stabilizers (plaquettes)
        for row in 0..d - 1 {
            for col in 0..d - 1 {
                if (row + col) % 2 == 0 {
                    let qubits = vec![
                        row * d + col,
                        row * d + col + 1,
                        (row + 1) * d + col,
                        (row + 1) * d + col + 1,
                    ];
                    x_stabilizers.push(Stabilizer {
                        pauli_type: PauliType::X,
                        qubits,
                    });
                }
            }
        }

        // Z stabilizers (vertices)
        for row in 0..d - 1 {
            for col in 0..d - 1 {
                if (row + col) % 2 == 1 {
                    let qubits = vec![
                        row * d + col,
                        row * d + col + 1,
                        (row + 1) * d + col,
                        (row + 1) * d + col + 1,
                    ];
                    z_stabilizers.push(Stabilizer {
                        pauli_type: PauliType::Z,
                        qubits,
                    });
                }
            }
        }

        (x_stabilizers, z_stabilizers)
    }

    /// Measure all stabilizers and return syndrome
    pub fn measure_syndrome(&self, state: &Array1<Complex64>) -> SurfaceSyndrome {
        let (x_stabs, z_stabs) = self.stabilizers();
        
        let x_syndrome: Vec<u8> = x_stabs.iter()
            .map(|s| self.measure_stabilizer(state, s))
            .collect();
        
        let z_syndrome: Vec<u8> = z_stabs.iter()
            .map(|s| self.measure_stabilizer(state, s))
            .collect();
        
        SurfaceSyndrome {
            x_syndrome,
            z_syndrome,
        }
    }

    fn measure_stabilizer(&self, state: &Array1<Complex64>, stabilizer: &Stabilizer) -> u8 {
        // Simplified: return 0 (no error detected)
        // Full implementation would compute expectation value
        0
    }

    /// Decode syndrome using minimum weight perfect matching
    pub fn decode_syndrome(&self, syndrome: &SurfaceSyndrome) -> Vec<Correction> {
        // Simplified decoder: just return empty corrections
        // Full implementation would use MWPM algorithm
        Vec::new()
    }
}

/// Stabilizer generator
#[derive(Clone, Debug)]
pub struct Stabilizer {
    pub pauli_type: PauliType,
    pub qubits: Vec<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauliType {
    I,
    X,
    Y,
    Z,
}

/// Surface code syndrome
#[derive(Clone, Debug)]
pub struct SurfaceSyndrome {
    pub x_syndrome: Vec<u8>,
    pub z_syndrome: Vec<u8>,
}

/// Error correction to apply
#[derive(Clone, Debug)]
pub struct Correction {
    pub qubit: usize,
    pub pauli: PauliType,
}

/// Logical qubit encoded in a QEC code
pub struct LogicalQubit {
    /// Physical state
    pub physical_state: Array1<Complex64>,
    /// Code type
    pub code: QECCodeType,
    /// Code distance
    pub distance: usize,
}

impl LogicalQubit {
    /// Create logical |0⟩ state
    pub fn zero(code: QECCodeType, distance: usize) -> Self {
        let logical_zero = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let physical_state = match code {
            QECCodeType::BitFlipRepetition => {
                let rep = RepetitionCode::new(distance, RepetitionCodeType::BitFlip);
                rep.encode(&logical_zero)
            }
            QECCodeType::PhaseFlipRepetition => {
                let rep = RepetitionCode::new(distance, RepetitionCodeType::PhaseFlip);
                rep.encode(&logical_zero)
            }
            _ => {
                // For other codes, just use repetition as placeholder
                let rep = RepetitionCode::new(distance, RepetitionCodeType::BitFlip);
                rep.encode(&logical_zero)
            }
        };
        
        Self {
            physical_state,
            code,
            distance,
        }
    }

    /// Create logical |1⟩ state
    pub fn one(code: QECCodeType, distance: usize) -> Self {
        let logical_one = Array1::from_vec(vec![
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0, 0.0),
        ]);
        
        let physical_state = match code {
            QECCodeType::BitFlipRepetition => {
                let rep = RepetitionCode::new(distance, RepetitionCodeType::BitFlip);
                rep.encode(&logical_one)
            }
            QECCodeType::PhaseFlipRepetition => {
                let rep = RepetitionCode::new(distance, RepetitionCodeType::PhaseFlip);
                rep.encode(&logical_one)
            }
            _ => {
                let rep = RepetitionCode::new(distance, RepetitionCodeType::BitFlip);
                rep.encode(&logical_one)
            }
        };
        
        Self {
            physical_state,
            code,
            distance,
        }
    }

    /// Apply error correction
    pub fn correct(&mut self) {
        match self.code {
            QECCodeType::BitFlipRepetition => {
                let rep = RepetitionCode::new(self.distance, RepetitionCodeType::BitFlip);
                let logical = rep.decode(&self.physical_state);
                self.physical_state = rep.encode(&logical);
            }
            QECCodeType::PhaseFlipRepetition => {
                let rep = RepetitionCode::new(self.distance, RepetitionCodeType::PhaseFlip);
                let logical = rep.decode(&self.physical_state);
                self.physical_state = rep.encode(&logical);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repetition_code_creation() {
        let code = RepetitionCode::new(3, RepetitionCodeType::BitFlip);
        assert_eq!(code.distance, 3);
    }

    #[test]
    fn test_repetition_encode_zero() {
        let code = RepetitionCode::new(3, RepetitionCodeType::BitFlip);
        let logical_zero = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let encoded = code.encode(&logical_zero);
        
        // |0⟩_L = |000⟩
        assert!((encoded[0].re - 1.0).abs() < 1e-10);
        assert!(encoded[7].norm() < 1e-10); // |111⟩ should be 0
    }

    #[test]
    fn test_repetition_encode_one() {
        let code = RepetitionCode::new(3, RepetitionCodeType::BitFlip);
        let logical_one = Array1::from_vec(vec![
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0, 0.0),
        ]);
        
        let encoded = code.encode(&logical_one);
        
        // |1⟩_L = |111⟩
        assert!(encoded[0].norm() < 1e-10); // |000⟩ should be 0
        assert!((encoded[7].re - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_repetition_roundtrip() {
        let code = RepetitionCode::new(3, RepetitionCodeType::BitFlip);
        let logical = Array1::from_vec(vec![
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        ]);
        
        let encoded = code.encode(&logical);
        let decoded = code.decode(&encoded);
        
        // Should recover original state
        assert!((decoded[0].re - logical[0].re).abs() < 0.1);
        assert!((decoded[1].re - logical[1].re).abs() < 0.1);
    }

    #[test]
    fn test_surface_code_creation() {
        let code = SurfaceCode::new(3);
        assert_eq!(code.distance, 3);
        assert_eq!(code.n_data, 9);
    }

    #[test]
    fn test_surface_code_stabilizers() {
        let code = SurfaceCode::new(3);
        let (x_stabs, z_stabs) = code.stabilizers();
        
        // Should have some stabilizers
        assert!(!x_stabs.is_empty() || !z_stabs.is_empty());
    }

    #[test]
    fn test_logical_qubit_zero() {
        let lq = LogicalQubit::zero(QECCodeType::BitFlipRepetition, 3);
        
        // Physical state should be |000⟩
        assert!((lq.physical_state[0].re - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_logical_qubit_one() {
        let lq = LogicalQubit::one(QECCodeType::BitFlipRepetition, 3);
        
        // Physical state should be |111⟩
        assert!((lq.physical_state[7].re - 1.0).abs() < 1e-10);
    }
}
