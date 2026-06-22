//! Evolution parameters

use std::time::Duration;

/// Evolution specification
#[derive(Debug, Clone)]
pub struct Evolution {
    /// Evolution method
    pub method: EvolutionMethod,
    /// Total evolution time
    pub duration: Duration,
    /// Number of time steps
    pub steps: usize,
}

/// Methods for time evolution
#[derive(Debug, Clone)]
pub enum EvolutionMethod {
    /// Schrödinger equation (closed system)
    Schrodinger,
    /// Lindblad master equation (Markovian open system)
    Lindblad,
    /// Hierarchical Equations of Motion (non-Markovian)
    HEOM {
        /// Hierarchy depth
        depth: usize,
    },
    /// Quantum Monte Carlo trajectories
    MonteCarlo {
        /// Number of trajectories
        trajectories: usize,
    },
    /// Variational method (find ground state)
    Variational {
        /// Ansatz type
        ansatz: VariationalAnsatz,
        /// Convergence tolerance
        tolerance: f64,
    },
}

/// Variational ansatz types
#[derive(Debug, Clone)]
pub enum VariationalAnsatz {
    /// Matrix Product State
    MPS {
        /// Maximum bond dimension
        bond_dim: usize,
    },
    /// Gaussian state
    Gaussian,
}

impl Evolution {
    /// Create Lindblad evolution
    pub fn lindblad(duration: Duration, steps: usize) -> Self {
        Self {
            method: EvolutionMethod::Lindblad,
            duration,
            steps,
        }
    }

    /// Create Schrödinger evolution
    pub fn schrodinger(duration: Duration, steps: usize) -> Self {
        Self {
            method: EvolutionMethod::Schrodinger,
            duration,
            steps,
        }
    }
}
