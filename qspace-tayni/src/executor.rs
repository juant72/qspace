//! Execute TAYNI programs in QSpace
//!
//! This module provides the bridge between TAYNI quantum programs
//! and the QSpace simulation substrate.

use qspace_core::ir::{QSpace, InitialState, ModeState, Observable};
use qspace_core::backends::{BackendSelector, BackendType, SimulationBackend, FockBackend};
use qspace_core::error::{Error, Result};
use std::collections::HashMap;
use ndarray::Array2;
use num_complex::Complex64;
use std::f64::consts::PI;

/// Executor for TAYNI programs within a QSpace
pub struct TayniExecutor {
    /// The quantum space substrate
    space: QSpace,
    /// Simulation backend (Fock for gate-level simulation)
    backend: FockBackend,
    /// Mapping from logical qubit names to mode indices
    qubit_map: HashMap<String, usize>,
    /// Classical register
    classical_register: Vec<bool>,
    /// Gate duration (for realistic timing)
    gate_duration_ns: f64,
}

impl TayniExecutor {
    /// Create a new executor for the given space
    pub fn new(space: QSpace) -> Result<Self> {
        // Use Fock backend for gate-level simulation (exact)
        let backend = FockBackend::new(&space)?;
        
        // Build qubit map from modes that look like qubits (spin-1/2 or 2-level bosonic)
        let mut qubit_map = HashMap::new();
        for (idx, mode) in space.modes.iter().enumerate() {
            if mode.dimension() == 2 {
                qubit_map.insert(mode.name().to_string(), idx);
            }
        }
        
        Ok(Self {
            space,
            backend,
            qubit_map,
            classical_register: Vec::new(),
            gate_duration_ns: 20.0, // Typical single-qubit gate duration
        })
    }
    
    /// Set gate duration for realistic timing
    pub fn with_gate_duration(mut self, duration_ns: f64) -> Self {
        self.gate_duration_ns = duration_ns;
        self
    }
    
    /// Initialize the quantum state
    pub fn initialize(&mut self) -> Result<()> {
        // Initialize all qubits to |0⟩
        let mut mode_states = HashMap::new();
        for (name, _) in &self.qubit_map {
            mode_states.insert(name.clone(), ModeState::Ground);
        }
        
        let initial = InitialState { mode_states };
        self.backend.initialize(&initial)?;
        
        // Reset classical register
        self.classical_register = vec![false; self.qubit_map.len()];
        
        Ok(())
    }
    
    /// Apply a single-qubit gate by applying the unitary to the state
    pub fn apply_gate(&mut self, gate: &Gate, qubit: &str) -> Result<()> {
        let qubit_idx = *self.qubit_map.get(qubit)
            .ok_or_else(|| Error::ModeNotFound(qubit.to_string()))?;
        
        // Get the unitary matrix for this gate
        let unitary = gate.to_matrix();
        
        // Apply the gate to the quantum state
        self.backend.apply_single_qubit_gate(qubit_idx, &unitary)?;
        
        // Simulate decoherence during gate time
        let dt = self.gate_duration_ns * 1e-9;
        self.backend.step(dt)?;
        
        Ok(())
    }
    
    /// Apply a two-qubit gate
    pub fn apply_two_qubit_gate(&mut self, gate: &TwoQubitGate, qubit1: &str, qubit2: &str) -> Result<()> {
        let idx1 = *self.qubit_map.get(qubit1)
            .ok_or_else(|| Error::ModeNotFound(qubit1.to_string()))?;
        let idx2 = *self.qubit_map.get(qubit2)
            .ok_or_else(|| Error::ModeNotFound(qubit2.to_string()))?;
        
        // Get the unitary matrix for this gate
        let unitary = gate.to_matrix();
        
        // Apply the gate to the quantum state
        self.backend.apply_two_qubit_gate(idx1, idx2, &unitary)?;
        
        // Two-qubit gates typically take longer
        let dt = self.gate_duration_ns * 5.0 * 1e-9;
        self.backend.step(dt)?;
        
        Ok(())
    }
    
    /// Measure a qubit
    pub fn measure(&mut self, qubit: &str) -> Result<bool> {
        if let Some(&idx) = self.qubit_map.get(qubit) {
            // Get population of excited state
            let population = self.backend.observe(&Observable::Population {
                mode: qubit.to_string(),
            })?;
            
            // Probabilistic measurement
            let random: f64 = rand_simple();
            let result = random < population;
            
            // Store in classical register
            if idx < self.classical_register.len() {
                self.classical_register[idx] = result;
            }
            
            // Collapse the state (simplified - just continue evolution)
            // In a full implementation, we would project the state
            
            Ok(result)
        } else {
            Err(Error::ModeNotFound(qubit.to_string()))
        }
    }
    
    /// Run a TAYNI program
    pub fn run(&mut self, program: &TayniProgram, shots: usize) -> Result<ExecutionResult> {
        let mut measurements = Vec::with_capacity(shots);
        
        for _ in 0..shots {
            // Initialize
            self.initialize()?;
            
            // Execute instructions
            for instruction in &program.instructions {
                match instruction {
                    Instruction::Gate { gate, qubit } => {
                        self.apply_gate(gate, qubit)?;
                    }
                    Instruction::TwoQubitGate { gate, qubit1, qubit2 } => {
                        self.apply_two_qubit_gate(gate, qubit1, qubit2)?;
                    }
                    Instruction::Measure { qubit, classical_bit } => {
                        let result = self.measure(qubit)?;
                        if *classical_bit < self.classical_register.len() {
                            self.classical_register[*classical_bit] = result;
                        }
                    }
                    Instruction::Barrier => {
                        // No-op for simulation
                    }
                    Instruction::Reset { qubit } => {
                        // Reset qubit to |0⟩
                        // Simplified: just measure and flip if needed
                        let result = self.measure(qubit)?;
                        if result {
                            self.apply_gate(&Gate::X, qubit)?;
                        }
                    }
                }
            }
            
            // Collect final measurements
            measurements.push(self.classical_register.clone());
        }
        
        Ok(ExecutionResult { measurements })
    }
    
    /// Get the current state purity
    pub fn purity(&self) -> Result<f64> {
        self.backend.observe(&Observable::Purity)
    }
    
    /// Get population of a qubit
    pub fn population(&self, qubit: &str) -> Result<f64> {
        self.backend.observe(&Observable::Population {
            mode: qubit.to_string(),
        })
    }
}

/// Single-qubit gates
#[derive(Debug, Clone, Copy)]
pub enum Gate {
    /// Identity
    I,
    /// Pauli X (NOT)
    X,
    /// Pauli Y
    Y,
    /// Pauli Z
    Z,
    /// Hadamard
    H,
    /// S gate (√Z)
    S,
    /// T gate (√S)
    T,
    /// Rotation around X
    Rx(f64),
    /// Rotation around Y
    Ry(f64),
    /// Rotation around Z
    Rz(f64),
}

impl Gate {
    /// Convert gate to 2x2 unitary matrix
    pub fn to_matrix(&self) -> Array2<Complex64> {
        let i = Complex64::i();
        let zero = Complex64::new(0.0, 0.0);
        let one = Complex64::new(1.0, 0.0);
        let sqrt2_inv = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        
        match self {
            Gate::I => Array2::from_shape_vec((2, 2), vec![
                one, zero,
                zero, one,
            ]).unwrap(),
            
            Gate::X => Array2::from_shape_vec((2, 2), vec![
                zero, one,
                one, zero,
            ]).unwrap(),
            
            Gate::Y => Array2::from_shape_vec((2, 2), vec![
                zero, -i,
                i, zero,
            ]).unwrap(),
            
            Gate::Z => Array2::from_shape_vec((2, 2), vec![
                one, zero,
                zero, -one,
            ]).unwrap(),
            
            Gate::H => Array2::from_shape_vec((2, 2), vec![
                sqrt2_inv, sqrt2_inv,
                sqrt2_inv, -sqrt2_inv,
            ]).unwrap(),
            
            Gate::S => Array2::from_shape_vec((2, 2), vec![
                one, zero,
                zero, i,
            ]).unwrap(),
            
            Gate::T => {
                let t_phase = (i * PI / 4.0).exp();
                Array2::from_shape_vec((2, 2), vec![
                    one, zero,
                    zero, t_phase,
                ]).unwrap()
            }
            
            Gate::Rx(theta) => {
                let c = Complex64::new((theta / 2.0).cos(), 0.0);
                let s = Complex64::new(0.0, -(theta / 2.0).sin());
                Array2::from_shape_vec((2, 2), vec![
                    c, s,
                    s, c,
                ]).unwrap()
            }
            
            Gate::Ry(theta) => {
                let c = Complex64::new((theta / 2.0).cos(), 0.0);
                let s = Complex64::new((theta / 2.0).sin(), 0.0);
                Array2::from_shape_vec((2, 2), vec![
                    c, -s,
                    s, c,
                ]).unwrap()
            }
            
            Gate::Rz(theta) => {
                let phase_neg = (-i * theta / 2.0).exp();
                let phase_pos = (i * theta / 2.0).exp();
                Array2::from_shape_vec((2, 2), vec![
                    phase_neg, zero,
                    zero, phase_pos,
                ]).unwrap()
            }
        }
    }
}

/// Two-qubit gates
#[derive(Debug, Clone, Copy)]
pub enum TwoQubitGate {
    /// Controlled-NOT
    CNOT,
    /// Controlled-Z
    CZ,
    /// SWAP
    SWAP,
    /// iSWAP
    ISWAP,
    /// Controlled rotation
    CRz(f64),
}

impl TwoQubitGate {
    /// Convert gate to 4x4 unitary matrix
    /// Basis order: |00⟩, |01⟩, |10⟩, |11⟩
    pub fn to_matrix(&self) -> Array2<Complex64> {
        let i = Complex64::i();
        let zero = Complex64::new(0.0, 0.0);
        let one = Complex64::new(1.0, 0.0);
        
        match self {
            TwoQubitGate::CNOT => Array2::from_shape_vec((4, 4), vec![
                one, zero, zero, zero,
                zero, one, zero, zero,
                zero, zero, zero, one,
                zero, zero, one, zero,
            ]).unwrap(),
            
            TwoQubitGate::CZ => Array2::from_shape_vec((4, 4), vec![
                one, zero, zero, zero,
                zero, one, zero, zero,
                zero, zero, one, zero,
                zero, zero, zero, -one,
            ]).unwrap(),
            
            TwoQubitGate::SWAP => Array2::from_shape_vec((4, 4), vec![
                one, zero, zero, zero,
                zero, zero, one, zero,
                zero, one, zero, zero,
                zero, zero, zero, one,
            ]).unwrap(),
            
            TwoQubitGate::ISWAP => Array2::from_shape_vec((4, 4), vec![
                one, zero, zero, zero,
                zero, zero, i, zero,
                zero, i, zero, zero,
                zero, zero, zero, one,
            ]).unwrap(),
            
            TwoQubitGate::CRz(theta) => {
                let phase_neg = (-i * theta / 2.0).exp();
                let phase_pos = (i * theta / 2.0).exp();
                Array2::from_shape_vec((4, 4), vec![
                    one, zero, zero, zero,
                    zero, one, zero, zero,
                    zero, zero, phase_neg, zero,
                    zero, zero, zero, phase_pos,
                ]).unwrap()
            }
        }
    }
}

/// A TAYNI program
#[derive(Debug, Clone)]
pub struct TayniProgram {
    /// Number of qubits
    pub num_qubits: usize,
    /// Number of classical bits
    pub num_classical_bits: usize,
    /// Instructions
    pub instructions: Vec<Instruction>,
}

impl TayniProgram {
    /// Create a new empty program
    pub fn new(num_qubits: usize, num_classical_bits: usize) -> Self {
        Self {
            num_qubits,
            num_classical_bits,
            instructions: Vec::new(),
        }
    }
    
    /// Add a single-qubit gate
    pub fn gate(&mut self, gate: Gate, qubit: &str) -> &mut Self {
        self.instructions.push(Instruction::Gate {
            gate,
            qubit: qubit.to_string(),
        });
        self
    }
    
    /// Add a two-qubit gate
    pub fn two_qubit_gate(&mut self, gate: TwoQubitGate, qubit1: &str, qubit2: &str) -> &mut Self {
        self.instructions.push(Instruction::TwoQubitGate {
            gate,
            qubit1: qubit1.to_string(),
            qubit2: qubit2.to_string(),
        });
        self
    }
    
    /// Add a measurement
    pub fn measure(&mut self, qubit: &str, classical_bit: usize) -> &mut Self {
        self.instructions.push(Instruction::Measure {
            qubit: qubit.to_string(),
            classical_bit,
        });
        self
    }
    
    /// Add a barrier
    pub fn barrier(&mut self) -> &mut Self {
        self.instructions.push(Instruction::Barrier);
        self
    }
}

/// Program instructions
#[derive(Debug, Clone)]
pub enum Instruction {
    /// Single-qubit gate
    Gate {
        gate: Gate,
        qubit: String,
    },
    /// Two-qubit gate
    TwoQubitGate {
        gate: TwoQubitGate,
        qubit1: String,
        qubit2: String,
    },
    /// Measurement
    Measure {
        qubit: String,
        classical_bit: usize,
    },
    /// Barrier (synchronization point)
    Barrier,
    /// Reset qubit to |0⟩
    Reset {
        qubit: String,
    },
}

/// Result of program execution
#[derive(Debug, Clone)]
pub struct ExecutionResult {
    /// Measurement results for each shot
    pub measurements: Vec<Vec<bool>>,
}

impl ExecutionResult {
    /// Get counts of each measurement outcome
    pub fn counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        
        for measurement in &self.measurements {
            let key: String = measurement.iter()
                .map(|&b| if b { '1' } else { '0' })
                .collect();
            *counts.entry(key).or_insert(0) += 1;
        }
        
        counts
    }
    
    /// Get probability of each outcome
    pub fn probabilities(&self) -> HashMap<String, f64> {
        let counts = self.counts();
        let total = self.measurements.len() as f64;
        
        counts.into_iter()
            .map(|(k, v)| (k, v as f64 / total))
            .collect()
    }
    
    /// Get expectation value (for single qubit)
    pub fn expectation(&self, bit: usize) -> f64 {
        let ones: usize = self.measurements.iter()
            .filter(|m| bit < m.len() && m[bit])
            .count();
        
        ones as f64 / self.measurements.len() as f64
    }
}

/// Simple pseudo-random number generator (for measurement)
fn rand_simple() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos as f64 / u32::MAX as f64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use qspace_core::ir::Mode;
    use qspace_core::units::Frequency;
    
    #[test]
    fn test_simple_program() {
        // Create a simple 2-qubit space
        let mut space = QSpace::new("test");
        space.add_mode(Mode::Spin {
            name: "q0".to_string(),
            spin: qspace_core::ir::Spin::half(),
            frequency: Frequency::ghz(5.0),
        });
        space.add_mode(Mode::Spin {
            name: "q1".to_string(),
            spin: qspace_core::ir::Spin::half(),
            frequency: Frequency::ghz(5.1),
        });
        
        let mut executor = TayniExecutor::new(space).unwrap();
        
        // Create a simple program: H on q0, measure
        let mut program = TayniProgram::new(2, 2);
        program.gate(Gate::H, "q0");
        program.measure("q0", 0);
        
        let result = executor.run(&program, 100).unwrap();
        
        // Should have roughly 50% |0⟩ and 50% |1⟩
        let probs = result.probabilities();
        println!("Probabilities: {:?}", probs);
    }
}
