//! QSpace WASM Bindings
//!
//! WebAssembly interface for running QSpace in the browser.

use wasm_bindgen::prelude::*;
use serde::{Serialize, Deserialize};

/// Gate operation for WASM interface
#[derive(Serialize, Deserialize, Clone)]
pub struct WasmGate {
    pub gate: String,
    pub qubit: Option<usize>,
    pub control: Option<usize>,
    pub target: Option<usize>,
    pub angle: Option<f64>,
}

/// Simulation result
#[derive(Serialize, Deserialize)]
pub struct SimulationResult {
    pub probabilities: Vec<f64>,
    pub state_vector_real: Vec<f64>,
    pub state_vector_imag: Vec<f64>,
    pub elapsed_us: f64,
}

/// Measurement result
#[derive(Serialize, Deserialize)]
pub struct MeasurementResult {
    pub counts: Vec<(String, u32)>,
    pub shots: u32,
}

/// QSpace WASM Session
#[wasm_bindgen]
pub struct QSpaceWasm {
    n_qubits: usize,
    circuit: Vec<WasmGate>,
    qpu_type: String,
    noise_enabled: bool,
    t1: f64,
    t2: f64,
    readout_error: f64,
}

#[wasm_bindgen]
impl QSpaceWasm {
    /// Create new QSpace session
    #[wasm_bindgen(constructor)]
    pub fn new(n_qubits: usize) -> Self {
        Self {
            n_qubits,
            circuit: Vec::new(),
            qpu_type: "ideal".to_string(),
            noise_enabled: false,
            t1: f64::INFINITY,
            t2: f64::INFINITY,
            readout_error: 0.0,
        }
    }

    /// Set QPU type
    #[wasm_bindgen]
    pub fn set_qpu(&mut self, qpu_type: &str) {
        self.qpu_type = qpu_type.to_string();
        match qpu_type {
            "ibm-eagle" => {
                self.noise_enabled = true;
                self.t1 = 100.0;
                self.t2 = 80.0;
                self.readout_error = 0.01;
            }
            "google-sycamore" => {
                self.noise_enabled = true;
                self.t1 = 15.0;
                self.t2 = 20.0;
                self.readout_error = 0.03;
            }
            "ionq-forte" => {
                self.noise_enabled = true;
                self.t1 = 1000.0;
                self.t2 = 500.0;
                self.readout_error = 0.005;
            }
            _ => {
                self.noise_enabled = false;
                self.t1 = f64::INFINITY;
                self.t2 = f64::INFINITY;
                self.readout_error = 0.0;
            }
        }
    }

    /// Add gate to circuit
    #[wasm_bindgen]
    pub fn add_gate(&mut self, gate: &str, qubit: usize) {
        self.circuit.push(WasmGate {
            gate: gate.to_string(),
            qubit: Some(qubit),
            control: None,
            target: None,
            angle: None,
        });
    }

    /// Add two-qubit gate
    #[wasm_bindgen]
    pub fn add_two_qubit_gate(&mut self, gate: &str, control: usize, target: usize) {
        self.circuit.push(WasmGate {
            gate: gate.to_string(),
            qubit: None,
            control: Some(control),
            target: Some(target),
            angle: None,
        });
    }

    /// Add rotation gate
    #[wasm_bindgen]
    pub fn add_rotation(&mut self, gate: &str, qubit: usize, angle: f64) {
        self.circuit.push(WasmGate {
            gate: gate.to_string(),
            qubit: Some(qubit),
            control: None,
            target: None,
            angle: Some(angle),
        });
    }

    /// Clear circuit
    #[wasm_bindgen]
    pub fn clear(&mut self) {
        self.circuit.clear();
    }

    /// Set number of qubits
    #[wasm_bindgen]
    pub fn set_qubits(&mut self, n: usize) {
        self.n_qubits = n;
        self.circuit.clear();
    }

    /// Get circuit as JSON
    #[wasm_bindgen]
    pub fn get_circuit_json(&self) -> String {
        serde_json::to_string(&self.circuit).unwrap_or_default()
    }

    /// Run simulation and return probabilities as JSON
    #[wasm_bindgen]
    pub fn simulate(&self) -> String {
        let dim = 1 << self.n_qubits;
        let mut state_re = vec![0.0; dim];
        let mut state_im = vec![0.0; dim];
        state_re[0] = 1.0;

        // Apply gates
        for gate in &self.circuit {
            match gate.gate.as_str() {
                "H" => {
                    if let Some(q) = gate.qubit {
                        apply_h(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "X" => {
                    if let Some(q) = gate.qubit {
                        apply_x(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "Y" => {
                    if let Some(q) = gate.qubit {
                        apply_y(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "Z" => {
                    if let Some(q) = gate.qubit {
                        apply_z(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "S" => {
                    if let Some(q) = gate.qubit {
                        apply_s(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "T" => {
                    if let Some(q) = gate.qubit {
                        apply_t(&mut state_re, &mut state_im, self.n_qubits, q);
                    }
                }
                "CNOT" | "CX" => {
                    if let (Some(c), Some(t)) = (gate.control, gate.target) {
                        apply_cnot(&mut state_re, &mut state_im, self.n_qubits, c, t);
                    }
                }
                "CZ" => {
                    if let (Some(c), Some(t)) = (gate.control, gate.target) {
                        apply_cz(&mut state_re, &mut state_im, self.n_qubits, c, t);
                    }
                }
                _ => {}
            }
        }

        // Calculate probabilities
        let probs: Vec<f64> = state_re.iter().zip(state_im.iter())
            .map(|(r, i)| r * r + i * i)
            .collect();

        let result = SimulationResult {
            probabilities: probs,
            state_vector_real: state_re,
            state_vector_imag: state_im,
            elapsed_us: 0.0,
        };

        serde_json::to_string(&result).unwrap_or_default()
    }

    /// Run multiple shots
    #[wasm_bindgen]
    pub fn run_shots(&self, shots: u32) -> String {
        use std::collections::HashMap;
        
        let mut counts: HashMap<String, u32> = HashMap::new();

        for _ in 0..shots {
            // Simulate
            let result_json = self.simulate();
            let result: SimulationResult = serde_json::from_str(&result_json).unwrap();

            // Sample
            let r: f64 = js_random();
            let mut cumulative = 0.0;
            let mut outcome = 0;

            for (i, p) in result.probabilities.iter().enumerate() {
                cumulative += p;
                if r < cumulative {
                    outcome = i;
                    break;
                }
            }

            // Apply readout error
            if self.noise_enabled {
                for q in 0..self.n_qubits {
                    if js_random() < self.readout_error {
                        outcome ^= 1 << q;
                    }
                }
            }

            let bitstring = format!("{:0width$b}", outcome, width = self.n_qubits);
            *counts.entry(bitstring).or_insert(0) += 1;
        }

        let counts_vec: Vec<(String, u32)> = counts.into_iter().collect();
        let result = MeasurementResult {
            counts: counts_vec,
            shots,
        };

        serde_json::to_string(&result).unwrap_or_default()
    }

    /// Export to QASM
    #[wasm_bindgen]
    pub fn to_qasm(&self) -> String {
        let mut qasm = format!(
            "OPENQASM 2.0;\ninclude \"qelib1.inc\";\n\nqreg q[{}];\ncreg c[{}];\n\n",
            self.n_qubits, self.n_qubits
        );

        for gate in &self.circuit {
            match gate.gate.as_str() {
                "H" | "X" | "Y" | "Z" | "S" | "T" => {
                    if let Some(q) = gate.qubit {
                        qasm.push_str(&format!("{} q[{}];\n", gate.gate.to_lowercase(), q));
                    }
                }
                "CNOT" | "CX" => {
                    if let (Some(c), Some(t)) = (gate.control, gate.target) {
                        qasm.push_str(&format!("cx q[{}], q[{}];\n", c, t));
                    }
                }
                "CZ" => {
                    if let (Some(c), Some(t)) = (gate.control, gate.target) {
                        qasm.push_str(&format!("cz q[{}], q[{}];\n", c, t));
                    }
                }
                "Rx" | "Ry" | "Rz" => {
                    if let (Some(q), Some(a)) = (gate.qubit, gate.angle) {
                        qasm.push_str(&format!("{}({}) q[{}];\n", gate.gate.to_lowercase(), a, q));
                    }
                }
                _ => {}
            }
        }

        qasm
    }
}

// Gate implementations
fn apply_h(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    let sqrt2 = 1.0 / std::f64::consts::SQRT_2;

    for i in 0..dim {
        if (i >> q) & 1 == 0 {
            let j = i | (1 << q);
            let a_re = re[i];
            let a_im = im[i];
            let b_re = re[j];
            let b_im = im[j];

            re[i] = sqrt2 * (a_re + b_re);
            im[i] = sqrt2 * (a_im + b_im);
            re[j] = sqrt2 * (a_re - b_re);
            im[j] = sqrt2 * (a_im - b_im);
        }
    }
}

fn apply_x(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> q) & 1 == 0 {
            let j = i | (1 << q);
            re.swap(i, j);
            im.swap(i, j);
        }
    }
}

fn apply_y(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> q) & 1 == 0 {
            let j = i | (1 << q);
            let a_re = re[i];
            let a_im = im[i];
            let b_re = re[j];
            let b_im = im[j];

            re[i] = b_im;
            im[i] = -b_re;
            re[j] = -a_im;
            im[j] = a_re;
        }
    }
}

fn apply_z(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> q) & 1 == 1 {
            re[i] = -re[i];
            im[i] = -im[i];
        }
    }
}

fn apply_s(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> q) & 1 == 1 {
            let tmp = re[i];
            re[i] = -im[i];
            im[i] = tmp;
        }
    }
}

fn apply_t(re: &mut [f64], im: &mut [f64], n: usize, q: usize) {
    let dim = 1 << n;
    let cos = std::f64::consts::FRAC_1_SQRT_2;
    let sin = std::f64::consts::FRAC_1_SQRT_2;

    for i in 0..dim {
        if (i >> q) & 1 == 1 {
            let a_re = re[i];
            let a_im = im[i];
            re[i] = cos * a_re - sin * a_im;
            im[i] = sin * a_re + cos * a_im;
        }
    }
}

fn apply_cnot(re: &mut [f64], im: &mut [f64], n: usize, c: usize, t: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> c) & 1 == 1 && (i >> t) & 1 == 0 {
            let j = i | (1 << t);
            re.swap(i, j);
            im.swap(i, j);
        }
    }
}

fn apply_cz(re: &mut [f64], im: &mut [f64], n: usize, c: usize, t: usize) {
    let dim = 1 << n;
    for i in 0..dim {
        if (i >> c) & 1 == 1 && (i >> t) & 1 == 1 {
            re[i] = -re[i];
            im[i] = -im[i];
        }
    }
}

// JavaScript random (for WASM)
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Math)]
    fn random() -> f64;
}

fn js_random() -> f64 {
    random()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bell_state() {
        let mut qspace = QSpaceWasm::new(2);
        qspace.add_gate("H", 0);
        qspace.add_two_qubit_gate("CNOT", 0, 1);
        
        let result_json = qspace.simulate();
        let result: SimulationResult = serde_json::from_str(&result_json).unwrap();
        
        assert!((result.probabilities[0] - 0.5).abs() < 0.01);
        assert!((result.probabilities[3] - 0.5).abs() < 0.01);
    }
}
