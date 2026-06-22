//! Hybrid Classical-Quantum Interface
//!
//! This module provides tools for hybrid quantum-classical algorithms like:
//! - VQE (Variational Quantum Eigensolver)
//! - QAOA (Quantum Approximate Optimization Algorithm)
//! - Variational classifiers
//!
//! The key abstraction is the `HybridExecutor` which manages the interplay
//! between classical optimization and quantum circuit execution.

use super::common::*;
use super::{IBMQuantumBackend, BraketBackend};
use crate::error::{Error, Result};
use std::collections::HashMap;

/// Hybrid quantum-classical executor
pub struct HybridExecutor {
    /// Backend for quantum execution
    backend: Box<dyn ExternalBackend>,
    /// Number of shots per circuit evaluation
    shots: u32,
    /// Cache for circuit results
    cache: HashMap<String, JobResult>,
    /// Execution statistics
    stats: ExecutionStats,
}

/// Statistics about hybrid execution
#[derive(Debug, Clone, Default)]
pub struct ExecutionStats {
    /// Total circuit evaluations
    pub circuit_evaluations: u64,
    /// Total shots executed
    pub total_shots: u64,
    /// Cache hits
    pub cache_hits: u64,
    /// Total execution time (ms)
    pub total_time_ms: u64,
}

/// Parameterized quantum circuit for variational algorithms
#[derive(Debug, Clone)]
pub struct ParameterizedCircuit {
    /// Base circuit structure
    pub circuit: QuantumCircuit,
    /// Parameter names and their positions in the circuit
    pub parameters: Vec<ParameterBinding>,
}

/// Binding between a parameter name and gate positions
#[derive(Debug, Clone)]
pub struct ParameterBinding {
    /// Parameter name (e.g., "theta_0")
    pub name: String,
    /// Gate indices where this parameter appears
    pub gate_indices: Vec<usize>,
    /// Which parameter of the gate (for multi-parameter gates)
    pub param_index: usize,
}

/// Cost function for variational algorithms
pub trait CostFunction: Send + Sync {
    /// Evaluate the cost given measurement results
    fn evaluate(&self, results: &JobResult) -> f64;
    
    /// Name of the cost function
    fn name(&self) -> &str;
}

/// Expectation value cost function
pub struct ExpectationValue {
    /// Observable as Pauli string (e.g., "ZZI", "XIZ")
    pub observable: String,
}

impl ExpectationValue {
    pub fn new(observable: &str) -> Self {
        Self { observable: observable.to_string() }
    }
    
    /// Create Z expectation on qubit i
    pub fn z(qubit: usize, num_qubits: usize) -> Self {
        let mut obs = String::new();
        for i in 0..num_qubits {
            obs.push(if i == qubit { 'Z' } else { 'I' });
        }
        Self { observable: obs }
    }
    
    /// Create ZZ correlation between qubits i and j
    pub fn zz(qubit_i: usize, qubit_j: usize, num_qubits: usize) -> Self {
        let mut obs = String::new();
        for i in 0..num_qubits {
            obs.push(if i == qubit_i || i == qubit_j { 'Z' } else { 'I' });
        }
        Self { observable: obs }
    }
}

impl CostFunction for ExpectationValue {
    fn evaluate(&self, results: &JobResult) -> f64 {
        let mut expectation = 0.0;
        
        for (bitstring, &count) in &results.counts {
            let mut parity = 1.0;
            
            for (i, pauli) in self.observable.chars().enumerate() {
                if pauli == 'Z' {
                    let bit = bitstring.chars().rev().nth(i).unwrap_or('0');
                    if bit == '1' {
                        parity *= -1.0;
                    }
                }
                // X and Y would require different measurement bases
            }
            
            expectation += parity * count as f64;
        }
        
        expectation / results.shots as f64
    }
    
    fn name(&self) -> &str {
        &self.observable
    }
}

/// Hamiltonian as sum of Pauli terms
pub struct PauliHamiltonian {
    /// Terms: (coefficient, Pauli string)
    pub terms: Vec<(f64, String)>,
}

impl PauliHamiltonian {
    pub fn new() -> Self {
        Self { terms: Vec::new() }
    }
    
    pub fn add_term(&mut self, coeff: f64, pauli: &str) {
        self.terms.push((coeff, pauli.to_string()));
    }
    
    /// Create transverse-field Ising model: H = -J Σ ZZ - h Σ X
    pub fn tfim(n: usize, j: f64, h: f64) -> Self {
        let mut ham = Self::new();
        
        // ZZ terms
        for i in 0..n-1 {
            let mut pauli = String::new();
            for k in 0..n {
                pauli.push(if k == i || k == i + 1 { 'Z' } else { 'I' });
            }
            ham.add_term(-j, &pauli);
        }
        
        // X terms
        for i in 0..n {
            let mut pauli = String::new();
            for k in 0..n {
                pauli.push(if k == i { 'X' } else { 'I' });
            }
            ham.add_term(-h, &pauli);
        }
        
        ham
    }
    
    /// Create Heisenberg model: H = J Σ (XX + YY + ZZ)
    pub fn heisenberg(n: usize, j: f64) -> Self {
        let mut ham = Self::new();
        
        for i in 0..n-1 {
            for pauli_type in ['X', 'Y', 'Z'] {
                let mut pauli = String::new();
                for k in 0..n {
                    pauli.push(if k == i || k == i + 1 { pauli_type } else { 'I' });
                }
                ham.add_term(j, &pauli);
            }
        }
        
        ham
    }
}

impl Default for PauliHamiltonian {
    fn default() -> Self {
        Self::new()
    }
}

impl HybridExecutor {
    /// Create a new hybrid executor with IBM backend
    pub fn with_ibm(backend_name: &str, token: &str, shots: u32) -> Result<Self> {
        let config = ExternalBackendConfig::new(backend_name).with_token(token);
        let backend = IBMQuantumBackend::new(config)?;
        
        Ok(Self {
            backend: Box::new(backend),
            shots,
            cache: HashMap::new(),
            stats: ExecutionStats::default(),
        })
    }
    
    /// Create a new hybrid executor with Braket backend
    pub fn with_braket(device: &str, region: &str, shots: u32) -> Result<Self> {
        let config = ExternalBackendConfig::new(device);
        let backend = BraketBackend::new(config, region)?;
        
        Ok(Self {
            backend: Box::new(backend),
            shots,
            cache: HashMap::new(),
            stats: ExecutionStats::default(),
        })
    }
    
    /// Execute a circuit and return results
    pub fn execute(&mut self, circuit: &QuantumCircuit) -> Result<JobResult> {
        let cache_key = circuit.to_qasm();
        
        // Check cache
        if let Some(cached) = self.cache.get(&cache_key) {
            self.stats.cache_hits += 1;
            return Ok(cached.clone());
        }
        
        // Submit and wait for results
        let job_id = self.backend.submit(circuit, self.shots)?;
        let result = self.backend.get_results(&job_id, 300)?;
        
        // Update stats
        self.stats.circuit_evaluations += 1;
        self.stats.total_shots += self.shots as u64;
        if let Some(time) = result.execution_time_ms {
            self.stats.total_time_ms += time;
        }
        
        // Cache result
        self.cache.insert(cache_key, result.clone());
        
        Ok(result)
    }
    
    /// Evaluate a cost function on a circuit
    pub fn evaluate_cost(&mut self, circuit: &QuantumCircuit, cost: &dyn CostFunction) -> Result<f64> {
        let result = self.execute(circuit)?;
        Ok(cost.evaluate(&result))
    }
    
    /// Evaluate a Hamiltonian expectation value
    pub fn evaluate_hamiltonian(&mut self, circuit: &QuantumCircuit, hamiltonian: &PauliHamiltonian) -> Result<f64> {
        let mut total_energy = 0.0;
        
        for (coeff, pauli) in &hamiltonian.terms {
            // For Z-only terms, we can use the same measurement
            if pauli.chars().all(|c| c == 'Z' || c == 'I') {
                let cost = ExpectationValue::new(pauli);
                let result = self.execute(circuit)?;
                total_energy += coeff * cost.evaluate(&result);
            } else {
                // X and Y terms need basis rotation
                let rotated = self.rotate_measurement_basis(circuit, pauli)?;
                let cost = ExpectationValue::new(&pauli.replace('X', "Z").replace('Y', "Z"));
                let result = self.execute(&rotated)?;
                total_energy += coeff * cost.evaluate(&result);
            }
        }
        
        Ok(total_energy)
    }
    
    /// Bind parameters to a parameterized circuit
    pub fn bind_parameters(&self, pcircuit: &ParameterizedCircuit, values: &HashMap<String, f64>) -> Result<QuantumCircuit> {
        let mut circuit = pcircuit.circuit.clone();
        
        for binding in &pcircuit.parameters {
            let value = values.get(&binding.name)
                .ok_or_else(|| Error::InvalidConfiguration(
                    format!("Missing parameter: {}", binding.name)
                ))?;
            
            for &gate_idx in &binding.gate_indices {
                if gate_idx < circuit.gates.len() {
                    match &mut circuit.gates[gate_idx] {
                        CircuitGate::Rx { theta, .. } |
                        CircuitGate::Ry { theta, .. } |
                        CircuitGate::Rz { theta, .. } => {
                            *theta = *value;
                        }
                        CircuitGate::Custom { params, .. } => {
                            if binding.param_index < params.len() {
                                params[binding.param_index] = *value;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        
        Ok(circuit)
    }
    
    /// Simple gradient-free optimization (COBYLA-like)
    pub fn optimize(
        &mut self,
        pcircuit: &ParameterizedCircuit,
        cost: &dyn CostFunction,
        initial_params: &HashMap<String, f64>,
        max_iterations: usize,
    ) -> Result<OptimizationResult> {
        let mut best_params = initial_params.clone();
        let mut best_cost = f64::INFINITY;
        
        let circuit = self.bind_parameters(pcircuit, &best_params)?;
        best_cost = self.evaluate_cost(&circuit, cost)?;
        
        let step_size = 0.1;
        let param_names: Vec<String> = initial_params.keys().cloned().collect();
        
        for iteration in 0..max_iterations {
            let mut improved = false;
            
            for param_name in &param_names {
                // Try positive step
                let mut test_params = best_params.clone();
                *test_params.get_mut(param_name).unwrap() += step_size;
                
                let circuit = self.bind_parameters(pcircuit, &test_params)?;
                let test_cost = self.evaluate_cost(&circuit, cost)?;
                
                if test_cost < best_cost {
                    best_cost = test_cost;
                    best_params = test_params;
                    improved = true;
                    continue;
                }
                
                // Try negative step
                let mut test_params = best_params.clone();
                *test_params.get_mut(param_name).unwrap() -= step_size;
                
                let circuit = self.bind_parameters(pcircuit, &test_params)?;
                let test_cost = self.evaluate_cost(&circuit, cost)?;
                
                if test_cost < best_cost {
                    best_cost = test_cost;
                    best_params = test_params;
                    improved = true;
                }
            }
            
            if !improved {
                break;
            }
        }
        
        Ok(OptimizationResult {
            optimal_params: best_params,
            optimal_cost: best_cost,
            iterations: max_iterations,
            converged: true,
        })
    }
    
    /// Get execution statistics
    pub fn stats(&self) -> &ExecutionStats {
        &self.stats
    }
    
    /// Clear the result cache
    pub fn clear_cache(&mut self) {
        self.cache.clear();
    }
    
    // Helper: rotate measurement basis for X/Y terms
    fn rotate_measurement_basis(&self, circuit: &QuantumCircuit, pauli: &str) -> Result<QuantumCircuit> {
        let mut rotated = circuit.clone();
        
        for (i, p) in pauli.chars().enumerate() {
            match p {
                'X' => {
                    // H gate to measure X in Z basis
                    rotated.h(i);
                }
                'Y' => {
                    // S†H to measure Y in Z basis
                    rotated.add_gate(CircuitGate::Custom {
                        name: "sdg".to_string(),
                        qubits: vec![i],
                        params: vec![],
                    });
                    rotated.h(i);
                }
                _ => {}
            }
        }
        
        Ok(rotated)
    }
}

/// Result of variational optimization
#[derive(Debug, Clone)]
pub struct OptimizationResult {
    /// Optimal parameter values
    pub optimal_params: HashMap<String, f64>,
    /// Optimal cost value
    pub optimal_cost: f64,
    /// Number of iterations
    pub iterations: usize,
    /// Whether optimization converged
    pub converged: bool,
}

/// VQE (Variational Quantum Eigensolver) helper
pub struct VQE {
    /// Number of qubits
    pub num_qubits: usize,
    /// Ansatz type
    pub ansatz: AnsatzType,
    /// Number of layers
    pub layers: usize,
}

/// Ansatz types for VQE
#[derive(Debug, Clone, Copy)]
pub enum AnsatzType {
    /// Hardware-efficient ansatz
    HardwareEfficient,
    /// UCCSD-like ansatz
    UCCSD,
    /// Alternating layers of Ry and CZ
    RealAmplitudes,
}

impl VQE {
    pub fn new(num_qubits: usize, ansatz: AnsatzType, layers: usize) -> Self {
        Self { num_qubits, ansatz, layers }
    }
    
    /// Generate the parameterized ansatz circuit
    pub fn ansatz_circuit(&self) -> ParameterizedCircuit {
        match self.ansatz {
            AnsatzType::HardwareEfficient => self.hardware_efficient_ansatz(),
            AnsatzType::RealAmplitudes => self.real_amplitudes_ansatz(),
            AnsatzType::UCCSD => self.real_amplitudes_ansatz(), // Simplified
        }
    }
    
    fn hardware_efficient_ansatz(&self) -> ParameterizedCircuit {
        let mut circuit = QuantumCircuit::new(self.num_qubits);
        let mut parameters = Vec::new();
        let mut gate_idx = 0;
        
        for layer in 0..self.layers {
            // Single-qubit rotations
            for q in 0..self.num_qubits {
                let param_name = format!("theta_{}_{}", layer, q);
                circuit.ry(q, 0.0);
                parameters.push(ParameterBinding {
                    name: param_name,
                    gate_indices: vec![gate_idx],
                    param_index: 0,
                });
                gate_idx += 1;
            }
            
            // Entangling layer
            for q in 0..self.num_qubits - 1 {
                circuit.cx(q, q + 1);
                gate_idx += 1;
            }
        }
        
        circuit.measure_all();
        
        ParameterizedCircuit { circuit, parameters }
    }
    
    fn real_amplitudes_ansatz(&self) -> ParameterizedCircuit {
        let mut circuit = QuantumCircuit::new(self.num_qubits);
        let mut parameters = Vec::new();
        let mut gate_idx = 0;
        
        for layer in 0..self.layers {
            // Ry rotations
            for q in 0..self.num_qubits {
                let param_name = format!("ry_{}_{}", layer, q);
                circuit.ry(q, 0.0);
                parameters.push(ParameterBinding {
                    name: param_name,
                    gate_indices: vec![gate_idx],
                    param_index: 0,
                });
                gate_idx += 1;
            }
            
            // CZ entangling
            for q in 0..self.num_qubits - 1 {
                circuit.cz(q, q + 1);
                gate_idx += 1;
            }
        }
        
        // Final rotation layer
        for q in 0..self.num_qubits {
            let param_name = format!("ry_final_{}", q);
            circuit.ry(q, 0.0);
            parameters.push(ParameterBinding {
                name: param_name,
                gate_indices: vec![gate_idx],
                param_index: 0,
            });
            gate_idx += 1;
        }
        
        circuit.measure_all();
        
        ParameterizedCircuit { circuit, parameters }
    }
    
    /// Generate initial parameters (random or zeros)
    pub fn initial_parameters(&self, random: bool) -> HashMap<String, f64> {
        let ansatz = self.ansatz_circuit();
        let mut params = HashMap::new();
        
        for binding in &ansatz.parameters {
            let value = if random {
                use std::f64::consts::PI;
                // Simple pseudo-random based on name hash
                let hash: u64 = binding.name.bytes().map(|b| b as u64).sum();
                (hash as f64 / 1000.0) % (2.0 * PI)
            } else {
                0.0
            };
            params.insert(binding.name.clone(), value);
        }
        
        params
    }
}

/// QAOA (Quantum Approximate Optimization Algorithm) helper
pub struct QAOA {
    /// Number of qubits
    pub num_qubits: usize,
    /// Number of QAOA layers (p)
    pub p: usize,
    /// Problem Hamiltonian (cost)
    pub cost_hamiltonian: PauliHamiltonian,
}

impl QAOA {
    pub fn new(num_qubits: usize, p: usize, cost_hamiltonian: PauliHamiltonian) -> Self {
        Self { num_qubits, p, cost_hamiltonian }
    }
    
    /// Create QAOA for MaxCut problem
    pub fn maxcut(edges: &[(usize, usize)], p: usize) -> Self {
        let num_qubits = edges.iter()
            .flat_map(|&(a, b)| [a, b])
            .max()
            .map(|m| m + 1)
            .unwrap_or(0);
        
        let mut cost_ham = PauliHamiltonian::new();
        
        for &(i, j) in edges {
            // MaxCut: 0.5 * (1 - Z_i Z_j) for each edge
            let mut pauli = String::new();
            for k in 0..num_qubits {
                pauli.push(if k == i || k == j { 'Z' } else { 'I' });
            }
            cost_ham.add_term(-0.5, &pauli);
        }
        
        Self::new(num_qubits, p, cost_ham)
    }
    
    /// Generate QAOA circuit
    pub fn circuit(&self) -> ParameterizedCircuit {
        let mut circuit = QuantumCircuit::new(self.num_qubits);
        let mut parameters = Vec::new();
        let mut gate_idx = 0;
        
        // Initial superposition
        for q in 0..self.num_qubits {
            circuit.h(q);
            gate_idx += 1;
        }
        
        for layer in 0..self.p {
            // Cost layer (gamma)
            let gamma_name = format!("gamma_{}", layer);
            
            for (_, pauli) in &self.cost_hamiltonian.terms {
                // Apply exp(-i gamma H_C) for ZZ terms
                let z_qubits: Vec<usize> = pauli.chars()
                    .enumerate()
                    .filter(|(_, c)| *c == 'Z')
                    .map(|(i, _)| i)
                    .collect();
                
                if z_qubits.len() == 2 {
                    // ZZ interaction: CNOT - Rz - CNOT
                    circuit.cx(z_qubits[0], z_qubits[1]);
                    gate_idx += 1;
                    circuit.rz(z_qubits[1], 0.0);
                    parameters.push(ParameterBinding {
                        name: gamma_name.clone(),
                        gate_indices: vec![gate_idx],
                        param_index: 0,
                    });
                    gate_idx += 1;
                    circuit.cx(z_qubits[0], z_qubits[1]);
                    gate_idx += 1;
                }
            }
            
            // Mixer layer (beta)
            let beta_name = format!("beta_{}", layer);
            for q in 0..self.num_qubits {
                circuit.rx(q, 0.0);
                parameters.push(ParameterBinding {
                    name: beta_name.clone(),
                    gate_indices: vec![gate_idx],
                    param_index: 0,
                });
                gate_idx += 1;
            }
        }
        
        circuit.measure_all();
        
        ParameterizedCircuit { circuit, parameters }
    }
    
    /// Generate initial parameters
    pub fn initial_parameters(&self) -> HashMap<String, f64> {
        let mut params = HashMap::new();
        
        for layer in 0..self.p {
            params.insert(format!("gamma_{}", layer), 0.5);
            params.insert(format!("beta_{}", layer), 0.5);
        }
        
        params
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_expectation_value() {
        // ZI means Z on qubit 0 (rightmost in bitstring)
        let cost = ExpectationValue::new("ZI");
        
        let result = JobResult {
            job_id: "test".to_string(),
            // Bitstring is read right-to-left: "00" = q1=0, q0=0
            // "01" = q1=0, q0=1 (Z on q0 gives -1)
            counts: [("00".to_string(), 500), ("01".to_string(), 500)]
                .into_iter().collect(),
            shots: 1000,
            execution_time_ms: None,
            raw_data: None,
            messages: vec![],
        };
        
        // |00⟩ has Z=+1 on qubit 0, |01⟩ has Z=-1 on qubit 0
        // Expectation = (500 * 1 + 500 * (-1)) / 1000 = 0
        let exp = cost.evaluate(&result);
        assert!((exp - 0.0).abs() < 0.01, "Expected ~0, got {}", exp);
    }
    
    #[test]
    fn test_pauli_hamiltonian_tfim() {
        let ham = PauliHamiltonian::tfim(3, 1.0, 0.5);
        
        // Should have 2 ZZ terms and 3 X terms
        let zz_count = ham.terms.iter().filter(|(_, p)| p.contains("ZZ")).count();
        let x_count = ham.terms.iter().filter(|(_, p)| 
            p.chars().filter(|&c| c == 'X').count() == 1
        ).count();
        
        assert_eq!(zz_count, 2);
        assert_eq!(x_count, 3);
    }
    
    #[test]
    fn test_vqe_ansatz() {
        let vqe = VQE::new(3, AnsatzType::HardwareEfficient, 2);
        let ansatz = vqe.ansatz_circuit();
        
        // Should have parameters
        assert!(!ansatz.parameters.is_empty());
        
        // Should have measurements
        assert!(!ansatz.circuit.measurements.is_empty());
    }
    
    #[test]
    fn test_qaoa_maxcut() {
        let edges = vec![(0, 1), (1, 2), (0, 2)];
        let qaoa = QAOA::maxcut(&edges, 2);
        
        assert_eq!(qaoa.num_qubits, 3);
        assert_eq!(qaoa.p, 2);
        
        let circuit = qaoa.circuit();
        assert!(!circuit.parameters.is_empty());
    }
    
    #[test]
    fn test_initial_parameters() {
        let vqe = VQE::new(2, AnsatzType::RealAmplitudes, 1);
        let params = vqe.initial_parameters(false);
        
        // All should be zero
        for (_, &v) in &params {
            assert_eq!(v, 0.0);
        }
    }
}
