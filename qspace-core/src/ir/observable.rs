//! Observables to measure

/// An observable to measure
#[derive(Debug, Clone)]
pub enum Observable {
    /// Photon number ⟨a†a⟩
    PhotonNumber {
        mode: String,
    },
    /// Population of each level
    Population {
        mode: String,
    },
    /// Quadrature ⟨X_θ⟩ where X_θ = (ae^{-iθ} + a†e^{iθ})/√2
    Quadrature {
        mode: String,
        angle: f64,
    },
    /// Coherence between two modes
    Coherence {
        mode_a: String,
        mode_b: String,
    },
    /// Entanglement measure
    Entanglement {
        mode_a: String,
        mode_b: String,
        measure: EntanglementMeasure,
    },
    /// Wigner function
    Wigner {
        mode: String,
        /// Grid points in each direction
        grid_size: usize,
        /// Range in phase space
        range: f64,
    },
    /// Purity Tr(ρ²)
    Purity,
    /// Total energy ⟨H⟩
    Energy,
    /// Custom expectation value
    Custom {
        name: String,
        /// Operator specification (to be defined)
        operator: String,
    },
}

/// Entanglement measures
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EntanglementMeasure {
    /// Von Neumann entropy of reduced state
    VonNeumannEntropy,
    /// Logarithmic negativity
    Negativity,
    /// Concurrence (for 2-qubit systems)
    Concurrence,
    /// Mutual information I(A:B)
    MutualInformation,
}

impl Observable {
    /// Create photon number observable
    pub fn photon_number(mode: impl Into<String>) -> Self {
        Observable::PhotonNumber { mode: mode.into() }
    }

    /// Create population observable
    pub fn population(mode: impl Into<String>) -> Self {
        Observable::Population { mode: mode.into() }
    }

    /// Create entanglement observable
    pub fn entanglement(mode_a: impl Into<String>, mode_b: impl Into<String>) -> Self {
        Observable::Entanglement {
            mode_a: mode_a.into(),
            mode_b: mode_b.into(),
            measure: EntanglementMeasure::VonNeumannEntropy,
        }
    }

    /// Create Wigner function observable
    pub fn wigner(mode: impl Into<String>, grid_size: usize, range: f64) -> Self {
        Observable::Wigner {
            mode: mode.into(),
            grid_size,
            range,
        }
    }
}
