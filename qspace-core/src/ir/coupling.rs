//! Couplings between modes

use crate::units::Frequency;
use std::collections::HashMap;

/// A coupling between quantum modes
#[derive(Debug, Clone)]
pub struct Coupling {
    /// Type of coupling
    pub coupling_type: CouplingType,
    /// Names of coupled modes
    pub modes: Vec<String>,
    /// Coupling strength
    pub strength: Frequency,
    /// Additional parameters
    pub parameters: HashMap<String, f64>,
}

/// Types of coupling interactions
#[derive(Debug, Clone, PartialEq)]
pub enum CouplingType {
    /// Dipole interaction (Jaynes-Cummings): g(a†σ⁻ + aσ⁺)
    Dipole,
    /// Dispersive coupling: χ a†a σz
    Dispersive,
    /// Hopping/beam-splitter: J(a†b + ab†)
    Hopping,
    /// Kerr self-interaction: K a†a†aa
    Kerr,
    /// Cross-Kerr interaction: χ a†a b†b
    CrossKerr,
    /// Heisenberg exchange: J(σx⊗σx + σy⊗σy + σz⊗σz)
    Heisenberg,
    /// Ising interaction: J σz⊗σz
    Ising,
    /// Förster energy transfer
    Forster,
    /// Custom coupling type
    Custom(String),
}

impl Coupling {
    /// Create a new dipole coupling (Jaynes-Cummings)
    pub fn dipole(mode_a: impl Into<String>, mode_b: impl Into<String>, strength: Frequency) -> Self {
        Self {
            coupling_type: CouplingType::Dipole,
            modes: vec![mode_a.into(), mode_b.into()],
            strength,
            parameters: HashMap::new(),
        }
    }

    /// Create a new hopping coupling
    pub fn hopping(mode_a: impl Into<String>, mode_b: impl Into<String>, strength: Frequency) -> Self {
        Self {
            coupling_type: CouplingType::Hopping,
            modes: vec![mode_a.into(), mode_b.into()],
            strength,
            parameters: HashMap::new(),
        }
    }

    /// Create a Heisenberg coupling
    pub fn heisenberg(
        spin_a: impl Into<String>,
        spin_b: impl Into<String>,
        jx: f64,
        jy: f64,
        jz: f64,
    ) -> Self {
        let mut params = HashMap::new();
        params.insert("Jx".to_string(), jx);
        params.insert("Jy".to_string(), jy);
        params.insert("Jz".to_string(), jz);

        Self {
            coupling_type: CouplingType::Heisenberg,
            modes: vec![spin_a.into(), spin_b.into()],
            strength: Frequency::hz(1.0), // Normalized
            parameters: params,
        }
    }
    
    /// Get the names of coupled modes
    pub fn mode_names(&self) -> &[String] {
        &self.modes
    }
}
