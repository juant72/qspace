//! Common types and traits for external backends

use crate::error::{Error, Result};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

/// Trait for external quantum backends (cloud services, real hardware)
pub trait ExternalBackend: Send + Sync {
    /// Get backend name
    fn name(&self) -> &str;
    
    /// Get backend capabilities
    fn capabilities(&self) -> &BackendCapabilities;
    
    /// Check if backend is available
    fn is_available(&self) -> Result<bool>;
    
    /// Submit a circuit for execution
    fn submit(&self, circuit: &QuantumCircuit, shots: u32) -> Result<String>;
    
    /// Get job status
    fn job_status(&self, job_id: &str) -> Result<JobStatus>;
    
    /// Get job results (blocks until complete or timeout)
    fn get_results(&self, job_id: &str, timeout_secs: u64) -> Result<JobResult>;
    
    /// Cancel a running job
    fn cancel(&self, job_id: &str) -> Result<()>;
    
    /// Get hardware topology
    fn topology(&self) -> Option<&HardwareTopology>;
    
    /// Transpile circuit for this backend
    fn transpile(&self, circuit: &QuantumCircuit) -> Result<QuantumCircuit>;
}

/// Configuration for external backends
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExternalBackendConfig {
    /// API token or key
    pub api_token: Option<String>,
    /// API endpoint URL
    pub endpoint: Option<String>,
    /// Backend/device name
    pub backend_name: String,
    /// Additional options
    pub options: HashMap<String, String>,
}

impl ExternalBackendConfig {
    pub fn new(backend_name: &str) -> Self {
        Self {
            api_token: None,
            endpoint: None,
            backend_name: backend_name.to_string(),
            options: HashMap::new(),
        }
    }
    
    pub fn with_token(mut self, token: &str) -> Self {
        self.api_token = Some(token.to_string());
        self
    }
    
    pub fn with_endpoint(mut self, endpoint: &str) -> Self {
        self.endpoint = Some(endpoint.to_string());
        self
    }
    
    pub fn with_option(mut self, key: &str, value: &str) -> Self {
        self.options.insert(key.to_string(), value.to_string());
        self
    }
}

/// Job execution status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum JobStatus {
    /// Job is queued
    Queued { position: Option<u32> },
    /// Job is running
    Running { progress: Option<f32> },
    /// Job completed successfully
    Completed,
    /// Job failed
    Failed { error: String },
    /// Job was cancelled
    Cancelled,
    /// Unknown status
    Unknown,
}

impl JobStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(self, JobStatus::Completed | JobStatus::Failed { .. } | JobStatus::Cancelled)
    }
}

/// Results from a quantum job
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobResult {
    /// Job identifier
    pub job_id: String,
    /// Measurement counts: bitstring -> count
    pub counts: HashMap<String, u32>,
    /// Total number of shots
    pub shots: u32,
    /// Execution time in milliseconds
    pub execution_time_ms: Option<u64>,
    /// Raw data from backend
    pub raw_data: Option<serde_json::Value>,
    /// Any warnings or messages
    pub messages: Vec<String>,
}

impl JobResult {
    /// Get probability of a specific outcome
    pub fn probability(&self, bitstring: &str) -> f64 {
        self.counts.get(bitstring)
            .map(|&c| c as f64 / self.shots as f64)
            .unwrap_or(0.0)
    }
    
    /// Get most likely outcome
    pub fn most_likely(&self) -> Option<(&str, f64)> {
        self.counts.iter()
            .max_by_key(|(_, count)| *count)
            .map(|(bs, &count)| (bs.as_str(), count as f64 / self.shots as f64))
    }
    
    /// Get expectation value of Z measurement on qubit i
    pub fn expectation_z(&self, qubit: usize) -> f64 {
        let mut exp = 0.0;
        for (bitstring, &count) in &self.counts {
            let bit = bitstring.chars().rev().nth(qubit).unwrap_or('0');
            let sign = if bit == '0' { 1.0 } else { -1.0 };
            exp += sign * count as f64;
        }
        exp / self.shots as f64
    }
}

/// Quantum circuit representation for external backends
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuantumCircuit {
    /// Number of qubits
    pub num_qubits: usize,
    /// Number of classical bits
    pub num_clbits: usize,
    /// Circuit name
    pub name: String,
    /// Gates in order
    pub gates: Vec<CircuitGate>,
    /// Measurement mappings: qubit -> classical bit
    pub measurements: Vec<(usize, usize)>,
    /// Metadata
    pub metadata: HashMap<String, String>,
}

impl QuantumCircuit {
    pub fn new(num_qubits: usize) -> Self {
        Self {
            num_qubits,
            num_clbits: num_qubits,
            name: "circuit".to_string(),
            gates: Vec::new(),
            measurements: Vec::new(),
            metadata: HashMap::new(),
        }
    }
    
    pub fn with_name(mut self, name: &str) -> Self {
        self.name = name.to_string();
        self
    }
    
    /// Add a gate
    pub fn add_gate(&mut self, gate: CircuitGate) {
        self.gates.push(gate);
    }
    
    /// Add measurement on all qubits
    pub fn measure_all(&mut self) {
        for i in 0..self.num_qubits {
            self.measurements.push((i, i));
        }
    }
    
    /// Add single-qubit gate
    pub fn h(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::H { qubit });
    }
    
    pub fn x(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::X { qubit });
    }
    
    pub fn y(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::Y { qubit });
    }
    
    pub fn z(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::Z { qubit });
    }
    
    pub fn rx(&mut self, qubit: usize, theta: f64) {
        self.add_gate(CircuitGate::Rx { qubit, theta });
    }
    
    pub fn ry(&mut self, qubit: usize, theta: f64) {
        self.add_gate(CircuitGate::Ry { qubit, theta });
    }
    
    pub fn rz(&mut self, qubit: usize, theta: f64) {
        self.add_gate(CircuitGate::Rz { qubit, theta });
    }
    
    pub fn s(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::S { qubit });
    }
    
    pub fn t(&mut self, qubit: usize) {
        self.add_gate(CircuitGate::T { qubit });
    }
    
    /// Add two-qubit gates
    pub fn cx(&mut self, control: usize, target: usize) {
        self.add_gate(CircuitGate::CX { control, target });
    }
    
    pub fn cz(&mut self, control: usize, target: usize) {
        self.add_gate(CircuitGate::CZ { control, target });
    }
    
    pub fn swap(&mut self, qubit1: usize, qubit2: usize) {
        self.add_gate(CircuitGate::Swap { qubit1, qubit2 });
    }
    
    /// Circuit depth (longest path)
    pub fn depth(&self) -> usize {
        let mut qubit_depths = vec![0usize; self.num_qubits];
        
        for gate in &self.gates {
            match gate {
                CircuitGate::H { qubit } |
                CircuitGate::X { qubit } |
                CircuitGate::Y { qubit } |
                CircuitGate::Z { qubit } |
                CircuitGate::S { qubit } |
                CircuitGate::T { qubit } |
                CircuitGate::Rx { qubit, .. } |
                CircuitGate::Ry { qubit, .. } |
                CircuitGate::Rz { qubit, .. } => {
                    qubit_depths[*qubit] += 1;
                }
                CircuitGate::CX { control, target } |
                CircuitGate::CZ { control, target } => {
                    let max_depth = qubit_depths[*control].max(qubit_depths[*target]);
                    qubit_depths[*control] = max_depth + 1;
                    qubit_depths[*target] = max_depth + 1;
                }
                CircuitGate::Swap { qubit1, qubit2 } => {
                    let max_depth = qubit_depths[*qubit1].max(qubit_depths[*qubit2]);
                    qubit_depths[*qubit1] = max_depth + 1;
                    qubit_depths[*qubit2] = max_depth + 1;
                }
                CircuitGate::Barrier { .. } => {}
                CircuitGate::Custom { qubits, .. } => {
                    let max_depth = qubits.iter().map(|&q| qubit_depths[q]).max().unwrap_or(0);
                    for &q in qubits {
                        qubit_depths[q] = max_depth + 1;
                    }
                }
            }
        }
        
        qubit_depths.into_iter().max().unwrap_or(0)
    }
    
    /// Total gate count
    pub fn gate_count(&self) -> usize {
        self.gates.iter()
            .filter(|g| !matches!(g, CircuitGate::Barrier { .. }))
            .count()
    }
    
    /// Two-qubit gate count
    pub fn two_qubit_gate_count(&self) -> usize {
        self.gates.iter()
            .filter(|g| matches!(g, 
                CircuitGate::CX { .. } | 
                CircuitGate::CZ { .. } | 
                CircuitGate::Swap { .. }
            ))
            .count()
    }
    
    /// Convert to OpenQASM 2.0
    pub fn to_qasm(&self) -> String {
        let mut qasm = String::new();
        qasm.push_str("OPENQASM 2.0;\n");
        qasm.push_str("include \"qelib1.inc\";\n\n");
        qasm.push_str(&format!("qreg q[{}];\n", self.num_qubits));
        qasm.push_str(&format!("creg c[{}];\n\n", self.num_clbits));
        
        for gate in &self.gates {
            qasm.push_str(&gate.to_qasm());
            qasm.push('\n');
        }
        
        for (qubit, clbit) in &self.measurements {
            qasm.push_str(&format!("measure q[{}] -> c[{}];\n", qubit, clbit));
        }
        
        qasm
    }
}

/// Individual gate in a circuit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CircuitGate {
    // Single-qubit gates
    H { qubit: usize },
    X { qubit: usize },
    Y { qubit: usize },
    Z { qubit: usize },
    S { qubit: usize },
    T { qubit: usize },
    Rx { qubit: usize, theta: f64 },
    Ry { qubit: usize, theta: f64 },
    Rz { qubit: usize, theta: f64 },
    
    // Two-qubit gates
    CX { control: usize, target: usize },
    CZ { control: usize, target: usize },
    Swap { qubit1: usize, qubit2: usize },
    
    // Special
    Barrier { qubits: Vec<usize> },
    Custom { name: String, qubits: Vec<usize>, params: Vec<f64> },
}

impl CircuitGate {
    /// Convert to OpenQASM 2.0 instruction
    pub fn to_qasm(&self) -> String {
        match self {
            CircuitGate::H { qubit } => format!("h q[{}];", qubit),
            CircuitGate::X { qubit } => format!("x q[{}];", qubit),
            CircuitGate::Y { qubit } => format!("y q[{}];", qubit),
            CircuitGate::Z { qubit } => format!("z q[{}];", qubit),
            CircuitGate::S { qubit } => format!("s q[{}];", qubit),
            CircuitGate::T { qubit } => format!("t q[{}];", qubit),
            CircuitGate::Rx { qubit, theta } => format!("rx({}) q[{}];", theta, qubit),
            CircuitGate::Ry { qubit, theta } => format!("ry({}) q[{}];", theta, qubit),
            CircuitGate::Rz { qubit, theta } => format!("rz({}) q[{}];", theta, qubit),
            CircuitGate::CX { control, target } => format!("cx q[{}],q[{}];", control, target),
            CircuitGate::CZ { control, target } => format!("cz q[{}],q[{}];", control, target),
            CircuitGate::Swap { qubit1, qubit2 } => format!("swap q[{}],q[{}];", qubit1, qubit2),
            CircuitGate::Barrier { qubits } => {
                let qs: Vec<String> = qubits.iter().map(|q| format!("q[{}]", q)).collect();
                format!("barrier {};", qs.join(","))
            }
            CircuitGate::Custom { name, qubits, params } => {
                let qs: Vec<String> = qubits.iter().map(|q| format!("q[{}]", q)).collect();
                if params.is_empty() {
                    format!("{} {};", name, qs.join(","))
                } else {
                    let ps: Vec<String> = params.iter().map(|p| p.to_string()).collect();
                    format!("{}({}) {};", name, ps.join(","), qs.join(","))
                }
            }
        }
    }
}

/// Backend capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendCapabilities {
    /// Number of qubits
    pub num_qubits: usize,
    /// Supported gates
    pub basis_gates: Vec<String>,
    /// Maximum circuit depth
    pub max_depth: Option<usize>,
    /// Maximum shots per job
    pub max_shots: u32,
    /// Whether simulator or real hardware
    pub is_simulator: bool,
    /// Typical T1 time in microseconds
    pub t1_us: Option<f64>,
    /// Typical T2 time in microseconds
    pub t2_us: Option<f64>,
    /// Single-qubit gate error rate
    pub single_gate_error: Option<f64>,
    /// Two-qubit gate error rate
    pub two_gate_error: Option<f64>,
    /// Readout error rate
    pub readout_error: Option<f64>,
    /// Queue time estimate in seconds
    pub queue_time_estimate: Option<u64>,
}

impl Default for BackendCapabilities {
    fn default() -> Self {
        Self {
            num_qubits: 5,
            basis_gates: vec!["h".into(), "x".into(), "cx".into(), "rz".into()],
            max_depth: None,
            max_shots: 8192,
            is_simulator: true,
            t1_us: None,
            t2_us: None,
            single_gate_error: None,
            two_gate_error: None,
            readout_error: None,
            queue_time_estimate: None,
        }
    }
}

/// Hardware topology (connectivity graph)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareTopology {
    /// Number of qubits
    pub num_qubits: usize,
    /// Edges: pairs of connected qubits
    pub edges: Vec<(usize, usize)>,
    /// Qubit coordinates for visualization (optional)
    pub coordinates: Option<Vec<(f64, f64)>>,
}

impl HardwareTopology {
    /// Check if two qubits are directly connected
    pub fn are_connected(&self, q1: usize, q2: usize) -> bool {
        self.edges.iter().any(|&(a, b)| 
            (a == q1 && b == q2) || (a == q2 && b == q1)
        )
    }
    
    /// Get neighbors of a qubit
    pub fn neighbors(&self, qubit: usize) -> Vec<usize> {
        self.edges.iter()
            .filter_map(|&(a, b)| {
                if a == qubit { Some(b) }
                else if b == qubit { Some(a) }
                else { None }
            })
            .collect()
    }
    
    /// Create a linear chain topology
    pub fn linear(n: usize) -> Self {
        let edges: Vec<(usize, usize)> = (0..n-1).map(|i| (i, i+1)).collect();
        Self {
            num_qubits: n,
            edges,
            coordinates: Some((0..n).map(|i| (i as f64, 0.0)).collect()),
        }
    }
    
    /// Create a grid topology
    pub fn grid(rows: usize, cols: usize) -> Self {
        let n = rows * cols;
        let mut edges = Vec::new();
        
        for r in 0..rows {
            for c in 0..cols {
                let q = r * cols + c;
                if c + 1 < cols {
                    edges.push((q, q + 1));
                }
                if r + 1 < rows {
                    edges.push((q, q + cols));
                }
            }
        }
        
        let coordinates: Vec<(f64, f64)> = (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (c as f64, r as f64)))
            .collect();
        
        Self {
            num_qubits: n,
            edges,
            coordinates: Some(coordinates),
        }
    }
    
    /// Create IBM heavy-hex topology (simplified)
    pub fn heavy_hex(num_qubits: usize) -> Self {
        // Simplified heavy-hex for demonstration
        let mut edges = Vec::new();
        
        // Create a pattern similar to IBM's heavy-hex
        for i in 0..num_qubits.saturating_sub(1) {
            if i % 4 != 3 {
                edges.push((i, i + 1));
            }
        }
        
        // Add some cross-connections
        for i in (0..num_qubits.saturating_sub(4)).step_by(4) {
            if i + 4 < num_qubits {
                edges.push((i + 1, i + 4));
            }
        }
        
        Self {
            num_qubits,
            edges,
            coordinates: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_circuit_creation() {
        let mut circuit = QuantumCircuit::new(3);
        circuit.h(0);
        circuit.cx(0, 1);
        circuit.cx(1, 2);
        circuit.measure_all();
        
        assert_eq!(circuit.num_qubits, 3);
        assert_eq!(circuit.gate_count(), 3);
        assert_eq!(circuit.two_qubit_gate_count(), 2);
    }
    
    #[test]
    fn test_circuit_depth() {
        let mut circuit = QuantumCircuit::new(2);
        circuit.h(0);
        circuit.h(1);
        circuit.cx(0, 1);
        
        assert_eq!(circuit.depth(), 2);
    }
    
    #[test]
    fn test_qasm_generation() {
        let mut circuit = QuantumCircuit::new(2);
        circuit.h(0);
        circuit.cx(0, 1);
        circuit.measure_all();
        
        let qasm = circuit.to_qasm();
        assert!(qasm.contains("OPENQASM 2.0"));
        assert!(qasm.contains("h q[0]"));
        assert!(qasm.contains("cx q[0],q[1]"));
        assert!(qasm.contains("measure"));
    }
    
    #[test]
    fn test_job_result() {
        let result = JobResult {
            job_id: "test".to_string(),
            counts: [("00".to_string(), 500), ("11".to_string(), 500)]
                .into_iter().collect(),
            shots: 1000,
            execution_time_ms: Some(100),
            raw_data: None,
            messages: vec![],
        };
        
        assert!((result.probability("00") - 0.5).abs() < 0.01);
        assert!((result.probability("11") - 0.5).abs() < 0.01);
    }
    
    #[test]
    fn test_topology_linear() {
        let topo = HardwareTopology::linear(5);
        assert!(topo.are_connected(0, 1));
        assert!(topo.are_connected(1, 2));
        assert!(!topo.are_connected(0, 2));
    }
    
    #[test]
    fn test_topology_grid() {
        let topo = HardwareTopology::grid(2, 3);
        assert_eq!(topo.num_qubits, 6);
        assert!(topo.are_connected(0, 1)); // horizontal
        assert!(topo.are_connected(0, 3)); // vertical
        assert!(!topo.are_connected(0, 4)); // diagonal
    }
}
