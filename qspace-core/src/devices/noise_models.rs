//! Calibrated noise models based on real quantum hardware
//!
//! Provides realistic noise parameters from published experimental data
//! for various quantum computing platforms.

use crate::units::Frequency;
use std::collections::HashMap;

/// Noise model for a quantum device
#[derive(Debug, Clone)]
pub struct NoiseModel {
    /// Device name/type
    pub name: String,
    /// T1 relaxation times per qubit (seconds)
    pub t1: HashMap<String, f64>,
    /// T2 dephasing times per qubit (seconds)
    pub t2: HashMap<String, f64>,
    /// Single-qubit gate error rates
    pub single_gate_error: HashMap<String, f64>,
    /// Two-qubit gate error rates (keyed by "q0-q1")
    pub two_gate_error: HashMap<String, f64>,
    /// Readout error rates per qubit
    pub readout_error: HashMap<String, f64>,
    /// Gate times (seconds)
    pub gate_times: GateTimes,
    /// Thermal population (n_th)
    pub thermal_population: f64,
}

/// Gate execution times
#[derive(Debug, Clone)]
pub struct GateTimes {
    /// Single-qubit gate time (seconds)
    pub single_qubit: f64,
    /// Two-qubit gate time (seconds)
    pub two_qubit: f64,
    /// Measurement time (seconds)
    pub measurement: f64,
}

impl NoiseModel {
    /// Create noise model for IBM Quantum Eagle processor (127 qubits)
    /// Based on published specifications circa 2023-2024
    pub fn ibm_eagle() -> Self {
        let mut t1 = HashMap::new();
        let mut t2 = HashMap::new();
        let mut single_gate_error = HashMap::new();
        let mut two_gate_error = HashMap::new();
        let mut readout_error = HashMap::new();
        
        // Typical values for IBM Eagle (median across qubits)
        // T1 ~ 300 μs, T2 ~ 150 μs
        for i in 0..127 {
            let qubit = format!("q{}", i);
            t1.insert(qubit.clone(), 300e-6);
            t2.insert(qubit.clone(), 150e-6);
            single_gate_error.insert(qubit.clone(), 2.5e-4); // 0.025%
            readout_error.insert(qubit.clone(), 1.5e-2); // 1.5%
        }
        
        // Two-qubit gate errors (ECR gates) ~ 0.5-1%
        // Only nearest-neighbor connectivity
        for i in 0..126 {
            let key = format!("q{}-q{}", i, i + 1);
            two_gate_error.insert(key, 7e-3); // 0.7%
        }
        
        Self {
            name: "IBM Eagle (127Q)".to_string(),
            t1,
            t2,
            single_gate_error,
            two_gate_error,
            readout_error,
            gate_times: GateTimes {
                single_qubit: 35e-9,  // 35 ns
                two_qubit: 660e-9,    // 660 ns (ECR)
                measurement: 700e-9,  // 700 ns
            },
            thermal_population: 0.01, // ~1% thermal excitation
        }
    }
    
    /// Create noise model for Google Sycamore processor (53 qubits)
    /// Based on published Nature paper (2019) and updates
    pub fn google_sycamore() -> Self {
        let mut t1 = HashMap::new();
        let mut t2 = HashMap::new();
        let mut single_gate_error = HashMap::new();
        let mut two_gate_error = HashMap::new();
        let mut readout_error = HashMap::new();
        
        // Sycamore specs: T1 ~ 15 μs, T2 ~ 10 μs (shorter than IBM)
        for i in 0..53 {
            let qubit = format!("q{}", i);
            t1.insert(qubit.clone(), 15e-6);
            t2.insert(qubit.clone(), 10e-6);
            single_gate_error.insert(qubit.clone(), 1.5e-3); // 0.15%
            readout_error.insert(qubit.clone(), 3.8e-2); // 3.8%
        }
        
        // Two-qubit iSWAP-like gates ~ 0.5%
        for i in 0..52 {
            let key = format!("q{}-q{}", i, i + 1);
            two_gate_error.insert(key, 5e-3); // 0.5%
        }
        
        Self {
            name: "Google Sycamore (53Q)".to_string(),
            t1,
            t2,
            single_gate_error,
            two_gate_error,
            readout_error,
            gate_times: GateTimes {
                single_qubit: 25e-9,  // 25 ns
                two_qubit: 32e-9,     // 32 ns (iSWAP)
                measurement: 1000e-9, // 1 μs
            },
            thermal_population: 0.005,
        }
    }
    
    /// Create noise model for IonQ Aria (25 qubits)
    /// Trapped ion system with all-to-all connectivity
    pub fn ionq_aria() -> Self {
        let mut t1 = HashMap::new();
        let mut t2 = HashMap::new();
        let mut single_gate_error = HashMap::new();
        let mut two_gate_error = HashMap::new();
        let mut readout_error = HashMap::new();
        
        // Trapped ions have much longer coherence times
        // T1 ~ seconds, T2 ~ 1 second
        for i in 0..25 {
            let qubit = format!("q{}", i);
            t1.insert(qubit.clone(), 10.0); // 10 seconds
            t2.insert(qubit.clone(), 1.0);  // 1 second
            single_gate_error.insert(qubit.clone(), 3e-4); // 0.03%
            readout_error.insert(qubit.clone(), 5e-3); // 0.5%
        }
        
        // All-to-all connectivity with Mølmer-Sørensen gates
        for i in 0..25 {
            for j in (i + 1)..25 {
                let key = format!("q{}-q{}", i, j);
                two_gate_error.insert(key, 5e-3); // 0.5%
            }
        }
        
        Self {
            name: "IonQ Aria (25Q)".to_string(),
            t1,
            t2,
            single_gate_error,
            two_gate_error,
            readout_error,
            gate_times: GateTimes {
                single_qubit: 135e-6,  // 135 μs
                two_qubit: 600e-6,     // 600 μs (MS gate)
                measurement: 100e-6,   // 100 μs
            },
            thermal_population: 0.001,
        }
    }
    
    /// Create noise model for Rigetti Aspen-M (80 qubits)
    pub fn rigetti_aspen() -> Self {
        let mut t1 = HashMap::new();
        let mut t2 = HashMap::new();
        let mut single_gate_error = HashMap::new();
        let mut two_gate_error = HashMap::new();
        let mut readout_error = HashMap::new();
        
        for i in 0..80 {
            let qubit = format!("q{}", i);
            t1.insert(qubit.clone(), 25e-6);  // 25 μs
            t2.insert(qubit.clone(), 20e-6);  // 20 μs
            single_gate_error.insert(qubit.clone(), 5e-3); // 0.5%
            readout_error.insert(qubit.clone(), 5e-2); // 5%
        }
        
        // Octagonal lattice connectivity
        for i in 0..79 {
            let key = format!("q{}-q{}", i, i + 1);
            two_gate_error.insert(key, 2e-2); // 2%
        }
        
        Self {
            name: "Rigetti Aspen-M (80Q)".to_string(),
            t1,
            t2,
            single_gate_error,
            two_gate_error,
            readout_error,
            gate_times: GateTimes {
                single_qubit: 40e-9,
                two_qubit: 180e-9,
                measurement: 500e-9,
            },
            thermal_population: 0.02,
        }
    }
    
    /// Create a custom noise model
    pub fn custom(name: &str) -> NoiseModelBuilder {
        NoiseModelBuilder::new(name)
    }
    
    /// Get T1 for a qubit (returns default if not found)
    pub fn get_t1(&self, qubit: &str) -> f64 {
        *self.t1.get(qubit).unwrap_or(&100e-6)
    }
    
    /// Get T2 for a qubit (returns default if not found)
    pub fn get_t2(&self, qubit: &str) -> f64 {
        *self.t2.get(qubit).unwrap_or(&50e-6)
    }
    
    /// Get decay rate γ₁ = 1/T1
    pub fn get_gamma1(&self, qubit: &str) -> f64 {
        1.0 / self.get_t1(qubit)
    }
    
    /// Get pure dephasing rate γ_φ = 1/T2 - 1/(2T1)
    pub fn get_gamma_phi(&self, qubit: &str) -> f64 {
        let t1 = self.get_t1(qubit);
        let t2 = self.get_t2(qubit);
        (1.0 / t2 - 1.0 / (2.0 * t1)).max(0.0)
    }
    
    /// Convert to QSpace Environment specification
    pub fn to_environment(&self, qubits: &[&str]) -> crate::ir::Environment {
        use crate::ir::{Environment, Bath, BathType};
        
        let mut baths = Vec::new();
        
        for qubit in qubits {
            let qubit_str = qubit.to_string();
            
            // Add decay bath
            let gamma1 = self.get_gamma1(&qubit_str);
            baths.push(Bath {
                mode: qubit_str.clone(),
                bath_type: BathType::Decay {
                    gamma: Frequency::hz(gamma1),
                },
            });
            
            // Add dephasing bath
            let gamma_phi = self.get_gamma_phi(&qubit_str);
            if gamma_phi > 0.0 {
                baths.push(Bath {
                    mode: qubit_str.clone(),
                    bath_type: BathType::Dephasing {
                        gamma_phi: Frequency::hz(gamma_phi),
                    },
                });
            }
        }
        
        Environment {
            baths,
        }
    }
    
    /// Summary of noise model
    pub fn summary(&self) -> String {
        let avg_t1: f64 = self.t1.values().sum::<f64>() / self.t1.len().max(1) as f64;
        let avg_t2: f64 = self.t2.values().sum::<f64>() / self.t2.len().max(1) as f64;
        let avg_1q_err: f64 = self.single_gate_error.values().sum::<f64>() 
            / self.single_gate_error.len().max(1) as f64;
        let avg_2q_err: f64 = self.two_gate_error.values().sum::<f64>() 
            / self.two_gate_error.len().max(1) as f64;
        
        format!(
            "{}\n\
             ├─ Qubits: {}\n\
             ├─ Avg T1: {:.1} μs\n\
             ├─ Avg T2: {:.1} μs\n\
             ├─ 1Q gate error: {:.3}%\n\
             ├─ 2Q gate error: {:.2}%\n\
             └─ Gate times: 1Q={:.0}ns, 2Q={:.0}ns",
            self.name,
            self.t1.len(),
            avg_t1 * 1e6,
            avg_t2 * 1e6,
            avg_1q_err * 100.0,
            avg_2q_err * 100.0,
            self.gate_times.single_qubit * 1e9,
            self.gate_times.two_qubit * 1e9,
        )
    }
}

/// Builder for custom noise models
pub struct NoiseModelBuilder {
    model: NoiseModel,
}

impl NoiseModelBuilder {
    pub fn new(name: &str) -> Self {
        Self {
            model: NoiseModel {
                name: name.to_string(),
                t1: HashMap::new(),
                t2: HashMap::new(),
                single_gate_error: HashMap::new(),
                two_gate_error: HashMap::new(),
                readout_error: HashMap::new(),
                gate_times: GateTimes {
                    single_qubit: 50e-9,
                    two_qubit: 500e-9,
                    measurement: 1000e-9,
                },
                thermal_population: 0.01,
            },
        }
    }
    
    pub fn add_qubit(mut self, name: &str, t1: f64, t2: f64) -> Self {
        self.model.t1.insert(name.to_string(), t1);
        self.model.t2.insert(name.to_string(), t2);
        self
    }
    
    pub fn single_gate_error(mut self, qubit: &str, error: f64) -> Self {
        self.model.single_gate_error.insert(qubit.to_string(), error);
        self
    }
    
    pub fn two_gate_error(mut self, q1: &str, q2: &str, error: f64) -> Self {
        let key = format!("{}-{}", q1, q2);
        self.model.two_gate_error.insert(key, error);
        self
    }
    
    pub fn readout_error(mut self, qubit: &str, error: f64) -> Self {
        self.model.readout_error.insert(qubit.to_string(), error);
        self
    }
    
    pub fn gate_times(mut self, single: f64, two: f64, measurement: f64) -> Self {
        self.model.gate_times = GateTimes {
            single_qubit: single,
            two_qubit: two,
            measurement,
        };
        self
    }
    
    pub fn thermal_population(mut self, n_th: f64) -> Self {
        self.model.thermal_population = n_th;
        self
    }
    
    pub fn build(self) -> NoiseModel {
        self.model
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ibm_eagle_model() {
        let model = NoiseModel::ibm_eagle();
        
        assert_eq!(model.t1.len(), 127);
        assert!((model.get_t1("q0") - 300e-6).abs() < 1e-10);
        assert!((model.get_t2("q0") - 150e-6).abs() < 1e-10);
        
        println!("{}", model.summary());
    }
    
    #[test]
    fn test_ionq_long_coherence() {
        let model = NoiseModel::ionq_aria();
        
        // IonQ should have much longer T1
        assert!(model.get_t1("q0") > 1.0); // > 1 second
        
        println!("{}", model.summary());
    }
    
    #[test]
    fn test_custom_model() {
        let model = NoiseModel::custom("Test Device")
            .add_qubit("q0", 100e-6, 50e-6)
            .add_qubit("q1", 120e-6, 60e-6)
            .single_gate_error("q0", 1e-3)
            .single_gate_error("q1", 1e-3)
            .two_gate_error("q0", "q1", 1e-2)
            .gate_times(30e-9, 200e-9, 500e-9)
            .build();
        
        assert_eq!(model.t1.len(), 2);
        assert!((model.get_t1("q0") - 100e-6).abs() < 1e-10);
        
        println!("{}", model.summary());
    }
    
    #[test]
    fn test_gamma_calculation() {
        let model = NoiseModel::ibm_eagle();
        
        let gamma1 = model.get_gamma1("q0");
        let gamma_phi = model.get_gamma_phi("q0");
        
        // γ₁ = 1/T1 ≈ 3333 Hz for T1 = 300 μs
        assert!((gamma1 - 1.0 / 300e-6).abs() < 1.0);
        
        // γ_φ should be positive
        assert!(gamma_phi >= 0.0);
        
        println!("γ₁ = {:.0} Hz, γ_φ = {:.0} Hz", gamma1, gamma_phi);
    }
    
    #[test]
    fn test_to_environment() {
        let model = NoiseModel::ibm_eagle();
        let env = model.to_environment(&["q0", "q1"]);
        
        // Should have decay + dephasing for each qubit
        assert!(env.baths.len() >= 2);
    }
}
