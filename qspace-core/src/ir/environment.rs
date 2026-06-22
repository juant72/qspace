//! Environment and decoherence

use crate::units::{Frequency, Temperature};

/// Environment specification (decoherence sources)
#[derive(Debug, Clone)]
pub struct Environment {
    /// Baths coupled to modes
    pub baths: Vec<Bath>,
}

/// A bath coupled to a mode
#[derive(Debug, Clone)]
pub struct Bath {
    /// Name of the mode this bath couples to
    pub mode: String,
    /// Type of bath
    pub bath_type: BathType,
}

/// Types of environmental baths
#[derive(Debug, Clone)]
pub enum BathType {
    /// Thermal bath with photon loss and thermal excitation
    Thermal {
        /// Mean thermal photon number
        n_th: f64,
        /// Loss rate (κ)
        kappa: Frequency,
    },
    /// Pure decay (spontaneous emission)
    Decay {
        /// Decay rate (γ)
        gamma: Frequency,
    },
    /// Pure dephasing
    Dephasing {
        /// Dephasing rate (γ_φ)
        gamma_phi: Frequency,
    },
    /// Structured phonon bath (for non-Markovian dynamics)
    PhononBath {
        /// Spectral density type
        spectral_density: SpectralDensity,
        /// Reorganization energy (λ)
        lambda: Frequency,
        /// Cutoff frequency (γ)
        gamma: Frequency,
        /// Temperature
        temperature: Temperature,
    },
}

/// Spectral density functions for phonon baths
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpectralDensity {
    /// Drude-Lorentz: J(ω) = 2λγω/(ω² + γ²)
    DrudeLorentz,
    /// Ohmic: J(ω) = ηω exp(-ω/ωc)
    Ohmic,
    /// Super-Ohmic: J(ω) = ηω³ exp(-ω/ωc)
    SuperOhmic,
}

impl Environment {
    /// Create a new empty environment
    pub fn new() -> Self {
        Self { baths: Vec::new() }
    }

    /// Add a thermal bath to a mode
    pub fn add_thermal(&mut self, mode: impl Into<String>, n_th: f64, kappa: Frequency) -> &mut Self {
        self.baths.push(Bath {
            mode: mode.into(),
            bath_type: BathType::Thermal { n_th, kappa },
        });
        self
    }

    /// Add decay to a mode
    pub fn add_decay(&mut self, mode: impl Into<String>, gamma: Frequency) -> &mut Self {
        self.baths.push(Bath {
            mode: mode.into(),
            bath_type: BathType::Decay { gamma },
        });
        self
    }
    
    /// Add pure dephasing to a mode
    pub fn add_dephasing(&mut self, mode: impl Into<String>, gamma_phi: Frequency) -> &mut Self {
        self.baths.push(Bath {
            mode: mode.into(),
            bath_type: BathType::Dephasing { gamma_phi },
        });
        self
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}
