//! Transmon qubit device
//!
//! Implements a transmon superconducting qubit with emergent properties
//! computed from the underlying quantum substrate.

use crate::units::Frequency;
use crate::ir::{Mode, Coupling, CouplingType, Environment, BathType};
use std::f64::consts::PI;

/// Transmon superconducting qubit
#[derive(Debug, Clone)]
pub struct TransmonDevice {
    /// Name of this device
    pub name: String,
    /// Charging energy Ec
    pub ec: Frequency,
    /// Josephson energy Ej  
    pub ej: Frequency,
    /// Coupling to resonator
    pub coupling: Frequency,
    /// Name of coupled resonator mode
    pub coupled_mode: String,
    /// Number of levels to include (typically 2-4)
    pub levels: usize,
}

/// Substrate information for property calculation
#[derive(Debug, Clone)]
pub struct SubstrateInfo {
    pub mode_frequency: Frequency,
    pub mode_loss: Frequency,
    pub thermal_photons: f64,
    pub temperature_kelvin: f64,
}

/// Computed device properties
#[derive(Debug, Clone)]
pub struct TransmonProperties {
    /// Qubit frequency ω_q
    pub frequency: Frequency,
    /// Anharmonicity α (negative for transmon)
    pub anharmonicity: Frequency,
    /// T1 relaxation time (seconds)
    pub t1_seconds: f64,
    /// T2 dephasing time (seconds)
    pub t2_seconds: f64,
    /// Dispersive shift χ
    pub dispersive_shift: Frequency,
    /// Detuning from resonator Δ
    pub detuning: Frequency,
    /// Ej/Ec ratio (should be >> 1 for transmon)
    pub ej_ec_ratio: f64,
    /// Effective coupling in dispersive regime
    pub effective_coupling: Frequency,
}

impl TransmonDevice {
    /// Create a new transmon with typical parameters
    pub fn new(
        name: impl Into<String>,
        ec: Frequency,
        ej: Frequency,
        coupling: Frequency,
        coupled_mode: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            ec,
            ej,
            coupling,
            coupled_mode: coupled_mode.into(),
            levels: 3, // Include |0⟩, |1⟩, |2⟩ by default
        }
    }
    
    /// Create a transmon with typical superconducting circuit parameters
    pub fn typical(name: impl Into<String>, coupled_mode: impl Into<String>) -> Self {
        Self::new(
            name,
            Frequency::mhz(250.0),  // Ec ~ 250 MHz
            Frequency::ghz(15.0),   // Ej ~ 15 GHz
            Frequency::mhz(100.0),  // g ~ 100 MHz
            coupled_mode,
        )
    }
    
    /// Set number of levels
    pub fn with_levels(mut self, levels: usize) -> Self {
        self.levels = levels.max(2);
        self
    }

    /// Compute properties from substrate
    pub fn compute_properties(&self, substrate: &SubstrateInfo) -> TransmonProperties {
        let ej = self.ej.to_hz();
        let ec = self.ec.to_hz();
        let g = self.coupling.to_hz();
        let omega_r = substrate.mode_frequency.to_hz();
        let kappa = substrate.mode_loss.to_hz();

        // Ej/Ec ratio - should be >> 1 for transmon regime
        let ej_ec_ratio = ej / ec;

        // Transmon frequency: ω_q ≈ √(8 Ej Ec) - Ec
        let omega_q = (8.0 * ej * ec).sqrt() - ec;

        // Anharmonicity: α ≈ -Ec
        let alpha = -ec;

        // Detuning from resonator
        let delta = omega_q - omega_r;

        // Dispersive shift: χ ≈ g²α / (Δ(Δ+α))
        // Valid when |Δ| >> g (dispersive regime)
        let chi = if delta.abs() > g {
            g.powi(2) * alpha / (delta * (delta + alpha))
        } else {
            // Near resonance - use different formula
            g.powi(2) / delta
        };

        // T1 from Purcell effect: T1_purcell ≈ Δ² / (g² κ)
        let t1_purcell = if kappa > 0.0 && g > 0.0 {
            delta.powi(2) / (g.powi(2) * kappa)
        } else {
            f64::INFINITY
        };
        
        // Intrinsic T1 (typical value for transmons)
        let t1_intrinsic = 50e-6; // 50 μs typical
        
        // Total T1: 1/T1 = 1/T1_purcell + 1/T1_intrinsic
        let t1 = 1.0 / (1.0 / t1_purcell + 1.0 / t1_intrinsic);

        // T2 limited by T1 and pure dephasing
        // T2 ≤ 2*T1, typically T2 ~ T1 for transmons
        let t2 = t1.min(2.0 * t1);

        // Effective coupling in dispersive regime
        let g_eff = g * (alpha / (delta + alpha)).abs().sqrt();

        TransmonProperties {
            frequency: Frequency::hz(omega_q),
            anharmonicity: Frequency::hz(alpha),
            t1_seconds: t1,
            t2_seconds: t2,
            dispersive_shift: Frequency::hz(chi),
            detuning: Frequency::hz(delta),
            ej_ec_ratio,
            effective_coupling: Frequency::hz(g_eff),
        }
    }
    
    /// Generate the mode representation for this transmon
    pub fn to_mode(&self, substrate: &SubstrateInfo) -> Mode {
        let props = self.compute_properties(substrate);
        
        // Transmon is approximated as an anharmonic oscillator
        // For simulation, we use a bosonic mode with limited levels
        Mode::Bosonic {
            name: self.name.clone(),
            cutoff: self.levels,
            frequency: props.frequency,
        }
    }
    
    /// Generate the coupling to the resonator
    pub fn to_coupling(&self, substrate: &SubstrateInfo) -> Coupling {
        let props = self.compute_properties(substrate);
        
        // In dispersive regime, use dispersive coupling
        // In resonant regime, use Jaynes-Cummings
        if props.detuning.to_hz().abs() > self.coupling.to_hz() * 5.0 {
            // Dispersive regime
            Coupling {
                coupling_type: CouplingType::Dispersive,
                modes: vec![self.name.clone(), self.coupled_mode.clone()],
                strength: props.dispersive_shift,
                parameters: std::collections::HashMap::new(),
            }
        } else {
            // Near-resonant: Jaynes-Cummings
            Coupling::dipole(&self.name, &self.coupled_mode, self.coupling)
        }
    }
    
    /// Generate environment (decoherence) for this transmon
    pub fn to_environment(&self, substrate: &SubstrateInfo) -> Environment {
        let props = self.compute_properties(substrate);
        
        let mut env = Environment::new();
        
        // T1 decay
        let gamma = 1.0 / props.t1_seconds;
        env.add_decay(&self.name, Frequency::hz(gamma));
        
        // Pure dephasing (T_phi)
        // 1/T2 = 1/(2*T1) + 1/T_phi
        // T_phi = 1 / (1/T2 - 1/(2*T1))
        let t_phi = 1.0 / (1.0 / props.t2_seconds - 0.5 / props.t1_seconds);
        if t_phi > 0.0 && t_phi < f64::INFINITY {
            let gamma_phi = 1.0 / t_phi;
            env.add_dephasing(&self.name, Frequency::hz(gamma_phi));
        }
        
        env
    }
    
    /// Check if transmon is in valid regime
    pub fn validate(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        
        let ej = self.ej.to_hz();
        let ec = self.ec.to_hz();
        let ratio = ej / ec;
        
        if ratio < 20.0 {
            warnings.push(format!(
                "Ej/Ec = {:.1} is low. Transmon regime requires Ej/Ec >> 1 (typically > 50)",
                ratio
            ));
        }
        
        if ratio > 100.0 {
            warnings.push(format!(
                "Ej/Ec = {:.1} is very high. Anharmonicity may be too small for qubit operation",
                ratio
            ));
        }
        
        if self.levels < 2 {
            warnings.push("Transmon needs at least 2 levels".to_string());
        }
        
        warnings
    }
}

impl TransmonProperties {
    /// Print a summary of the properties
    pub fn summary(&self) -> String {
        format!(
            "Transmon Properties:\n\
             - Frequency: {:.3} GHz\n\
             - Anharmonicity: {:.1} MHz\n\
             - Ej/Ec ratio: {:.1}\n\
             - Detuning: {:.1} MHz\n\
             - Dispersive shift: {:.3} MHz\n\
             - T1: {:.1} μs\n\
             - T2: {:.1} μs",
            self.frequency.to_ghz(),
            self.anharmonicity.to_mhz(),
            self.ej_ec_ratio,
            self.detuning.to_mhz(),
            self.dispersive_shift.to_mhz(),
            self.t1_seconds * 1e6,
            self.t2_seconds * 1e6,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_typical_transmon() {
        let transmon = TransmonDevice::typical("q0", "resonator");
        
        let substrate = SubstrateInfo {
            mode_frequency: Frequency::ghz(7.0),
            mode_loss: Frequency::mhz(1.0),
            thermal_photons: 0.01,
            temperature_kelvin: 0.02,
        };
        
        let props = transmon.compute_properties(&substrate);
        
        // Check reasonable values
        assert!(props.frequency.to_ghz() > 4.0 && props.frequency.to_ghz() < 8.0);
        assert!(props.anharmonicity.to_mhz() < 0.0); // Negative
        assert!(props.t1_seconds > 1e-6); // > 1 μs
        assert!(props.ej_ec_ratio > 50.0);
    }
    
    #[test]
    fn test_dispersive_regime() {
        let transmon = TransmonDevice::new(
            "q0",
            Frequency::mhz(200.0),
            Frequency::ghz(12.0),
            Frequency::mhz(50.0),
            "resonator",
        );
        
        let substrate = SubstrateInfo {
            mode_frequency: Frequency::ghz(7.0),
            mode_loss: Frequency::mhz(0.5),
            thermal_photons: 0.01,
            temperature_kelvin: 0.02,
        };
        
        let props = transmon.compute_properties(&substrate);
        
        // Should be in dispersive regime (large detuning)
        assert!(props.detuning.to_mhz().abs() > 100.0);
    }
}
