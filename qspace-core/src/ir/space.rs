//! QSpace definition

use super::{Mode, Coupling, CouplingType, Environment, Device, Evolution, Observable};
use std::collections::HashMap;

/// A complete quantum space definition
#[derive(Debug, Clone)]
pub struct QSpace {
    /// Name of the space
    pub name: String,
    /// Quantum modes in the space
    pub modes: Vec<Mode>,
    /// Couplings between modes
    pub couplings: Vec<Coupling>,
    /// Environment (decoherence)
    pub environment: Option<Environment>,
    /// Virtual hardware devices
    pub devices: Vec<Device>,
    /// Initial quantum state
    pub initial_state: Option<InitialState>,
    /// Evolution parameters
    pub evolution: Option<Evolution>,
    /// Observables to measure
    pub observables: Vec<Observable>,
}

/// Initial state specification
#[derive(Debug, Clone)]
pub struct InitialState {
    pub mode_states: HashMap<String, ModeState>,
}

/// State of a single mode
#[derive(Debug, Clone)]
pub enum ModeState {
    /// Vacuum state |0⟩
    Vacuum,
    /// Fock state |n⟩
    Fock(usize),
    /// Coherent state |α⟩
    Coherent(num_complex::Complex64),
    /// Thermal state with mean photon number n̄
    Thermal(f64),
    /// Ground state (for spins)
    Ground,
    /// Excited state (for spins)
    Excited,
    /// Superposition of states
    Superposition(Vec<(num_complex::Complex64, Box<ModeState>)>),
}

impl QSpace {
    /// Create a new empty space
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            modes: Vec::new(),
            couplings: Vec::new(),
            environment: None,
            devices: Vec::new(),
            initial_state: None,
            evolution: None,
            observables: Vec::new(),
        }
    }

    /// Add a mode to the space
    pub fn add_mode(&mut self, mode: Mode) -> &mut Self {
        self.modes.push(mode);
        self
    }

    /// Add a coupling between modes
    pub fn add_coupling(&mut self, coupling: Coupling) -> &mut Self {
        self.couplings.push(coupling);
        self
    }

    /// Check if the space can be simulated with Gaussian methods
    /// Gaussian states require: only bosonic modes, no Kerr nonlinearities,
    /// and only linear/quadratic couplings (hopping, not Jaynes-Cummings)
    pub fn is_gaussian(&self) -> bool {
        // Check all modes are bosonic
        let all_bosonic = self.modes.iter().all(|m| matches!(m, Mode::Bosonic { .. }));
        if !all_bosonic {
            return false;
        }
        
        // Check no nonlinear couplings
        let has_nonlinear = self.couplings.iter().any(|c| {
            matches!(
                c.coupling_type,
                CouplingType::Kerr 
                | CouplingType::CrossKerr 
                | CouplingType::Dipole  // Jaynes-Cummings is nonlinear
                | CouplingType::Heisenberg
                | CouplingType::Ising
            )
        });
        
        !has_nonlinear
    }

    /// Get total Hilbert space dimension
    pub fn hilbert_dimension(&self) -> usize {
        self.modes.iter().map(|m| m.dimension()).product()
    }
}
