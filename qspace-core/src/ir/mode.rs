//! Quantum modes

use crate::units::Frequency;

/// A quantum mode in the space
#[derive(Debug, Clone)]
pub enum Mode {
    /// Bosonic mode (photons, phonons, etc.)
    Bosonic {
        name: String,
        cutoff: usize,
        frequency: Frequency,
    },
    /// Spin mode
    Spin {
        name: String,
        spin: Spin,
        frequency: Frequency,
    },
    /// Fermionic mode
    Fermionic {
        name: String,
        sites: usize,
    },
}

/// Spin quantum number
#[derive(Debug, Clone, Copy)]
pub struct Spin {
    /// Numerator (e.g., 1 for spin-1/2)
    pub numerator: u32,
    /// Denominator (e.g., 2 for spin-1/2)
    pub denominator: u32,
}

impl Spin {
    pub fn half() -> Self {
        Self { numerator: 1, denominator: 2 }
    }

    pub fn one() -> Self {
        Self { numerator: 1, denominator: 1 }
    }

    pub fn to_f64(&self) -> f64 {
        self.numerator as f64 / self.denominator as f64
    }

    /// Number of states: 2S + 1
    pub fn dimension(&self) -> usize {
        (2 * self.numerator / self.denominator + 1) as usize
    }
}

impl Mode {
    /// Get the name of the mode
    pub fn name(&self) -> &str {
        match self {
            Mode::Bosonic { name, .. } => name,
            Mode::Spin { name, .. } => name,
            Mode::Fermionic { name, .. } => name,
        }
    }

    /// Get the dimension of the mode's Hilbert space
    pub fn dimension(&self) -> usize {
        match self {
            Mode::Bosonic { cutoff, .. } => *cutoff,
            Mode::Spin { spin, .. } => spin.dimension(),
            Mode::Fermionic { sites, .. } => 2usize.pow(*sites as u32),
        }
    }

    /// Get the frequency of the mode
    pub fn frequency(&self) -> Option<&Frequency> {
        match self {
            Mode::Bosonic { frequency, .. } => Some(frequency),
            Mode::Spin { frequency, .. } => Some(frequency),
            Mode::Fermionic { .. } => None,
        }
    }

    /// Create a new bosonic mode
    pub fn bosonic(name: impl Into<String>, cutoff: usize, frequency: Frequency) -> Self {
        Mode::Bosonic {
            name: name.into(),
            cutoff,
            frequency,
        }
    }

    /// Create a new spin-1/2 mode
    pub fn spin_half(name: impl Into<String>, frequency: Frequency) -> Self {
        Mode::Spin {
            name: name.into(),
            spin: Spin::half(),
            frequency,
        }
    }
}
