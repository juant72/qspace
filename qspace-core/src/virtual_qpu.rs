//! Virtual QPU Definitions
//!
//! This module allows creating custom virtual QPUs with specific:
//! - Qubit topology (connectivity)
//! - Native gate set
//! - Noise characteristics (T1, T2, gate errors)
//! - Physical constraints
//!
//! QPUs can emulate real hardware (IBM, Google, IonQ) or be fully custom.

use crate::views::qubit::{QubitView, Gate};
use crate::error::{Error, Result};
use std::collections::{HashMap, HashSet};

/// Qubit connectivity topology
#[derive(Clone, Debug)]
pub enum Topology {
    /// All qubits connected to all others
    FullyConnected,
    /// Linear chain: 0-1-2-3-...
    Linear,
    /// Ring: 0-1-2-...-n-0
    Ring,
    /// 2D Grid
    Grid { rows: usize, cols: usize },
    /// Heavy-hex (IBM style)
    HeavyHex { rows: usize, cols: usize },
    /// Custom connectivity map
    Custom(Vec<(usize, usize)>),
}

impl Topology {
    /// Get all edges (connected qubit pairs)
    pub fn edges(&self, n_qubits: usize) -> Vec<(usize, usize)> {
        match self {
            Topology::FullyConnected => {
                let mut edges = Vec::new();
                for i in 0..n_qubits {
                    for j in (i + 1)..n_qubits {
                        edges.push((i, j));
                    }
                }
                edges
            }
            Topology::Linear => {
                (0..n_qubits.saturating_sub(1)).map(|i| (i, i + 1)).collect()
            }
            Topology::Ring => {
                let mut edges: Vec<_> = (0..n_qubits.saturating_sub(1)).map(|i| (i, i + 1)).collect();
                if n_qubits > 2 {
                    edges.push((n_qubits - 1, 0));
                }
                edges
            }
            Topology::Grid { rows, cols } => {
                let mut edges = Vec::new();
                for r in 0..*rows {
                    for c in 0..*cols {
                        let idx = r * cols + c;
                        // Right neighbor
                        if c + 1 < *cols {
                            edges.push((idx, idx + 1));
                        }
                        // Down neighbor
                        if r + 1 < *rows {
                            edges.push((idx, idx + cols));
                        }
                    }
                }
                edges
            }
            Topology::HeavyHex { rows, cols } => {
                // Simplified heavy-hex pattern
                let mut edges = Vec::new();
                for r in 0..*rows {
                    for c in 0..*cols {
                        let idx = r * cols + c;
                        // Horizontal connections
                        if c + 1 < *cols {
                            edges.push((idx, idx + 1));
                        }
                        // Vertical connections (alternating pattern)
                        if r + 1 < *rows && (c + r) % 2 == 0 {
                            edges.push((idx, idx + cols));
                        }
                    }
                }
                edges
            }
            Topology::Custom(edges) => edges.clone(),
        }
    }

    /// Check if two qubits are connected
    pub fn are_connected(&self, n_qubits: usize, q1: usize, q2: usize) -> bool {
        if q1 == q2 {
            return false;
        }
        let (a, b) = if q1 < q2 { (q1, q2) } else { (q2, q1) };
        self.edges(n_qubits).contains(&(a, b))
    }
}

/// Native gate set supported by the QPU
#[derive(Clone, Debug)]
pub struct NativeGateSet {
    /// Single-qubit gates
    pub single_qubit: Vec<String>,
    /// Two-qubit gates
    pub two_qubit: Vec<String>,
    /// Measurement supported
    pub measurement: bool,
    /// Reset supported
    pub reset: bool,
}

impl Default for NativeGateSet {
    fn default() -> Self {
        Self {
            single_qubit: vec!["X".into(), "Y".into(), "Z".into(), "H".into(), 
                              "S".into(), "T".into(), "Rx".into(), "Ry".into(), "Rz".into()],
            two_qubit: vec!["CNOT".into(), "CZ".into()],
            measurement: true,
            reset: true,
        }
    }
}

impl NativeGateSet {
    /// IBM native gate set
    pub fn ibm() -> Self {
        Self {
            single_qubit: vec!["X".into(), "SX".into(), "Rz".into()],
            two_qubit: vec!["CX".into()],
            measurement: true,
            reset: true,
        }
    }

    /// Google native gate set
    pub fn google() -> Self {
        Self {
            single_qubit: vec!["X".into(), "Y".into(), "Z".into(), 
                              "X^0.5".into(), "Y^0.5".into(), "Rz".into()],
            two_qubit: vec!["CZ".into(), "iSWAP".into(), "SYC".into()],
            measurement: true,
            reset: true,
        }
    }

    /// IonQ native gate set
    pub fn ionq() -> Self {
        Self {
            single_qubit: vec!["Rx".into(), "Ry".into(), "Rz".into()],
            two_qubit: vec!["XX".into(), "MS".into()],
            measurement: true,
            reset: true,
        }
    }

    /// Universal gate set
    pub fn universal() -> Self {
        Self::default()
    }
}

/// Noise model for the QPU
#[derive(Clone, Debug)]
pub struct NoiseModel {
    /// T1 relaxation time per qubit (microseconds)
    pub t1: Vec<f64>,
    /// T2 dephasing time per qubit (microseconds)
    pub t2: Vec<f64>,
    /// Single-qubit gate error rates
    pub single_qubit_error: Vec<f64>,
    /// Two-qubit gate error rates (per edge)
    pub two_qubit_error: HashMap<(usize, usize), f64>,
    /// Readout error rates per qubit
    pub readout_error: Vec<f64>,
    /// Gate times (microseconds)
    pub single_qubit_time: f64,
    pub two_qubit_time: f64,
    pub measurement_time: f64,
}

impl NoiseModel {
    /// Create ideal (noiseless) model
    pub fn ideal(n_qubits: usize) -> Self {
        Self {
            t1: vec![f64::INFINITY; n_qubits],
            t2: vec![f64::INFINITY; n_qubits],
            single_qubit_error: vec![0.0; n_qubits],
            two_qubit_error: HashMap::new(),
            readout_error: vec![0.0; n_qubits],
            single_qubit_time: 0.0,
            two_qubit_time: 0.0,
            measurement_time: 0.0,
        }
    }

    /// Create uniform noise model
    pub fn uniform(n_qubits: usize, t1: f64, t2: f64, gate_error: f64, readout_error: f64) -> Self {
        Self {
            t1: vec![t1; n_qubits],
            t2: vec![t2; n_qubits],
            single_qubit_error: vec![gate_error; n_qubits],
            two_qubit_error: HashMap::new(),
            readout_error: vec![readout_error; n_qubits],
            single_qubit_time: 0.035,  // 35 ns
            two_qubit_time: 0.3,       // 300 ns
            measurement_time: 1.0,     // 1 μs
        }
    }

    /// IBM-like noise model
    pub fn ibm_like(n_qubits: usize) -> Self {
        Self::uniform(n_qubits, 100.0, 80.0, 0.001, 0.01)
    }

    /// Google-like noise model
    pub fn google_like(n_qubits: usize) -> Self {
        Self::uniform(n_qubits, 15.0, 20.0, 0.005, 0.03)
    }

    /// IonQ-like noise model
    pub fn ionq_like(n_qubits: usize) -> Self {
        Self::uniform(n_qubits, 1000.0, 500.0, 0.0001, 0.005)
    }
}

/// Virtual QPU specification
#[derive(Clone, Debug)]
pub struct VirtualQPU {
    /// Name of the QPU
    pub name: String,
    /// Number of qubits
    pub n_qubits: usize,
    /// Qubit topology
    pub topology: Topology,
    /// Native gate set
    pub gates: NativeGateSet,
    /// Noise model
    pub noise: NoiseModel,
    /// Maximum circuit depth
    pub max_depth: Option<usize>,
    /// Maximum shots per job
    pub max_shots: usize,
}

impl VirtualQPU {
    /// Create a new custom QPU
    pub fn new(name: &str, n_qubits: usize) -> Self {
        Self {
            name: name.to_string(),
            n_qubits,
            topology: Topology::FullyConnected,
            gates: NativeGateSet::default(),
            noise: NoiseModel::ideal(n_qubits),
            max_depth: None,
            max_shots: 100_000,
        }
    }

    /// IBM Eagle-like QPU (127 qubits)
    pub fn ibm_eagle() -> Self {
        Self {
            name: "IBM Eagle (Virtual)".to_string(),
            n_qubits: 127,
            topology: Topology::HeavyHex { rows: 11, cols: 12 },
            gates: NativeGateSet::ibm(),
            noise: NoiseModel::ibm_like(127),
            max_depth: Some(300),
            max_shots: 100_000,
        }
    }

    /// IBM Heron-like QPU (133 qubits)
    pub fn ibm_heron() -> Self {
        Self {
            name: "IBM Heron (Virtual)".to_string(),
            n_qubits: 133,
            topology: Topology::HeavyHex { rows: 11, cols: 13 },
            gates: NativeGateSet::ibm(),
            noise: NoiseModel::uniform(133, 200.0, 150.0, 0.0005, 0.008),
            max_depth: Some(500),
            max_shots: 100_000,
        }
    }

    /// Google Sycamore-like QPU (53 qubits)
    pub fn google_sycamore() -> Self {
        Self {
            name: "Google Sycamore (Virtual)".to_string(),
            n_qubits: 53,
            topology: Topology::Grid { rows: 6, cols: 9 },
            gates: NativeGateSet::google(),
            noise: NoiseModel::google_like(53),
            max_depth: Some(20),
            max_shots: 1_000_000,
        }
    }

    /// IonQ Forte-like QPU (32 qubits)
    pub fn ionq_forte() -> Self {
        Self {
            name: "IonQ Forte (Virtual)".to_string(),
            n_qubits: 32,
            topology: Topology::FullyConnected,
            gates: NativeGateSet::ionq(),
            noise: NoiseModel::ionq_like(32),
            max_depth: None,
            max_shots: 10_000,
        }
    }

    /// Ideal QPU (no noise, full connectivity)
    pub fn ideal(n_qubits: usize) -> Self {
        Self {
            name: format!("Ideal QPU ({} qubits)", n_qubits),
            n_qubits,
            topology: Topology::FullyConnected,
            gates: NativeGateSet::universal(),
            noise: NoiseModel::ideal(n_qubits),
            max_depth: None,
            max_shots: 1_000_000,
        }
    }

    /// Builder: set topology
    pub fn with_topology(mut self, topology: Topology) -> Self {
        self.topology = topology;
        self
    }

    /// Builder: set noise model
    pub fn with_noise(mut self, noise: NoiseModel) -> Self {
        self.noise = noise;
        self
    }

    /// Builder: set gate set
    pub fn with_gates(mut self, gates: NativeGateSet) -> Self {
        self.gates = gates;
        self
    }

    /// Check if a two-qubit gate can be applied directly
    pub fn can_apply_two_qubit(&self, q1: usize, q2: usize) -> bool {
        self.topology.are_connected(self.n_qubits, q1, q2)
    }

    /// Get connectivity graph as adjacency list
    pub fn connectivity(&self) -> HashMap<usize, Vec<usize>> {
        let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..self.n_qubits {
            adj.insert(i, Vec::new());
        }
        for (a, b) in self.topology.edges(self.n_qubits) {
            adj.get_mut(&a).unwrap().push(b);
            adj.get_mut(&b).unwrap().push(a);
        }
        adj
    }

    /// Print QPU info
    pub fn info(&self) -> String {
        let edges = self.topology.edges(self.n_qubits);
        format!(
            "╔══════════════════════════════════════════════════════════╗\n\
             ║  {}  \n\
             ╠══════════════════════════════════════════════════════════╣\n\
             ║  Qubits: {}                                              \n\
             ║  Connectivity: {} edges                                  \n\
             ║  Native 1Q gates: {:?}                                   \n\
             ║  Native 2Q gates: {:?}                                   \n\
             ║  T1: {:.1} μs (avg)                                      \n\
             ║  T2: {:.1} μs (avg)                                      \n\
             ║  1Q error: {:.4}%                                        \n\
             ║  Readout error: {:.2}%                                   \n\
             ║  Max depth: {}                                           \n\
             ║  Max shots: {}                                           \n\
             ╚══════════════════════════════════════════════════════════╝",
            self.name,
            self.n_qubits,
            edges.len(),
            self.gates.single_qubit,
            self.gates.two_qubit,
            self.noise.t1.iter().sum::<f64>() / self.n_qubits as f64,
            self.noise.t2.iter().sum::<f64>() / self.n_qubits as f64,
            self.noise.single_qubit_error.iter().sum::<f64>() / self.n_qubits as f64 * 100.0,
            self.noise.readout_error.iter().sum::<f64>() / self.n_qubits as f64 * 100.0,
            self.max_depth.map_or("unlimited".to_string(), |d| d.to_string()),
            self.max_shots,
        )
    }
}

/// QPU Executor - runs circuits on a virtual QPU
pub struct QPUExecutor {
    qpu: VirtualQPU,
    backend: QubitView,
    classical_bits: Vec<u8>,
    current_time: f64,  // Track time for decoherence
}

impl QPUExecutor {
    /// Create executor for a virtual QPU
    pub fn new(qpu: VirtualQPU) -> Result<Self> {
        let backend = QubitView::new(qpu.n_qubits)?;
        Ok(Self {
            classical_bits: vec![0; qpu.n_qubits],
            current_time: 0.0,
            qpu,
            backend,
        })
    }

    /// Reset to |0...0⟩
    pub fn reset(&mut self) -> Result<()> {
        self.backend = QubitView::new(self.qpu.n_qubits)?;
        self.classical_bits = vec![0; self.qpu.n_qubits];
        self.current_time = 0.0;
        Ok(())
    }

    /// Apply single-qubit gate
    pub fn apply(&mut self, gate: Gate, qubit: usize) -> Result<()> {
        if qubit >= self.qpu.n_qubits {
            return Err(Error::InvalidConfiguration(
                format!("Qubit {} out of range (QPU has {} qubits)", qubit, self.qpu.n_qubits)
            ));
        }

        // Apply gate
        self.backend.apply(gate, qubit)?;

        // Track time
        self.current_time += self.qpu.noise.single_qubit_time;

        Ok(())
    }

    /// Apply two-qubit gate
    pub fn apply2(&mut self, gate: Gate, q1: usize, q2: usize) -> Result<()> {
        if q1 >= self.qpu.n_qubits || q2 >= self.qpu.n_qubits {
            return Err(Error::InvalidConfiguration(
                format!("Qubit out of range")
            ));
        }

        // Check connectivity
        if !self.qpu.can_apply_two_qubit(q1, q2) {
            return Err(Error::InvalidConfiguration(
                format!("Qubits {} and {} are not connected in this QPU topology", q1, q2)
            ));
        }

        // Apply gate
        self.backend.apply2(gate, q1, q2)?;

        // Track time
        self.current_time += self.qpu.noise.two_qubit_time;

        Ok(())
    }

    /// Measure a qubit
    pub fn measure(&mut self, qubit: usize) -> Result<u8> {
        let probs = self.backend.probabilities();
        let dim = 1 << self.qpu.n_qubits;

        // Calculate probability of qubit being 1
        let mut prob_one = 0.0;
        for i in 0..dim {
            if (i >> qubit) & 1 == 1 {
                prob_one += probs[i];
            }
        }

        // Sample
        let r = rand_float();
        let mut result = if r < prob_one { 1 } else { 0 };

        // Apply readout error
        if rand_float() < self.qpu.noise.readout_error[qubit] {
            result = 1 - result;
        }

        self.classical_bits[qubit] = result;
        self.current_time += self.qpu.noise.measurement_time;

        Ok(result)
    }

    /// Measure all qubits
    pub fn measure_all(&mut self) -> Result<Vec<u8>> {
        let probs = self.backend.probabilities();

        // Sample from distribution
        let r = rand_float();
        let mut cumulative = 0.0;
        let mut result_idx = 0;

        for (i, p) in probs.iter().enumerate() {
            cumulative += p;
            if r < cumulative {
                result_idx = i;
                break;
            }
        }

        // Convert to bit vector with readout errors
        let mut results = vec![0u8; self.qpu.n_qubits];
        for q in 0..self.qpu.n_qubits {
            let bit = ((result_idx >> q) & 1) as u8;
            results[q] = if rand_float() < self.qpu.noise.readout_error[q] {
                1 - bit
            } else {
                bit
            };
        }

        self.classical_bits = results.clone();
        Ok(results)
    }

    /// Get probabilities
    pub fn probabilities(&self) -> Vec<f64> {
        self.backend.probabilities()
    }

    /// Get QPU info
    pub fn qpu(&self) -> &VirtualQPU {
        &self.qpu
    }

    /// Get elapsed time
    pub fn elapsed_time(&self) -> f64 {
        self.current_time
    }
}

fn rand_float() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    ((seed as f64 * 1.23456789) % 1.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_topology_linear() {
        let edges = Topology::Linear.edges(5);
        assert_eq!(edges, vec![(0, 1), (1, 2), (2, 3), (3, 4)]);
    }

    #[test]
    fn test_topology_ring() {
        let edges = Topology::Ring.edges(4);
        assert_eq!(edges, vec![(0, 1), (1, 2), (2, 3), (3, 0)]);
    }

    #[test]
    fn test_topology_grid() {
        let edges = Topology::Grid { rows: 2, cols: 2 }.edges(4);
        // 0-1
        // | |
        // 2-3
        assert!(edges.contains(&(0, 1)));
        assert!(edges.contains(&(0, 2)));
        assert!(edges.contains(&(1, 3)));
        assert!(edges.contains(&(2, 3)));
    }

    #[test]
    fn test_ibm_eagle() {
        let qpu = VirtualQPU::ibm_eagle();
        assert_eq!(qpu.n_qubits, 127);
        assert!(qpu.gates.two_qubit.contains(&"CX".to_string()));
    }

    #[test]
    fn test_executor() {
        let qpu = VirtualQPU::ideal(3);
        let mut exec = QPUExecutor::new(qpu).unwrap();

        exec.apply(Gate::H, 0).unwrap();
        exec.apply2(Gate::CNOT, 0, 1).unwrap();

        let probs = exec.probabilities();
        assert!((probs[0] - 0.5).abs() < 0.01);
        assert!((probs[3] - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_connectivity_check() {
        let qpu = VirtualQPU::new("test", 5).with_topology(Topology::Linear);
        
        assert!(qpu.can_apply_two_qubit(0, 1));
        assert!(qpu.can_apply_two_qubit(1, 2));
        assert!(!qpu.can_apply_two_qubit(0, 2));  // Not directly connected
        assert!(!qpu.can_apply_two_qubit(0, 4));  // Not directly connected
    }
}
