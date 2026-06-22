//! Quantum Substrate - The fundamental layer
//!
//! This module contains the paradigm-agnostic core of QSpace.
//! It knows nothing about qubits, gates, or any specific representation.
//! It only knows physics: Hilbert spaces, states, Hamiltonians, and evolution.

pub mod hilbert;
pub mod state;
pub mod hamiltonian;
pub mod evolution;
pub mod entanglement;
pub mod adaptive;
pub mod precision;

pub use hilbert::{HilbertSpace, Subsystem};
pub use state::{QuantumState, PureState, MixedState, Operator};
pub use hamiltonian::Hamiltonian;
pub use evolution::{Evolution, EvolutionType};
pub use entanglement::{EntanglementStructure, Bipartition};
pub use adaptive::{AdaptiveEvolver, AdaptiveConfig, AdaptiveResult};
pub use precision::{PrecisionReport, PrecisionAnalyzer, PrecisionWarning, ConvergenceChecker};

use crate::error::Result;

/// The Quantum Substrate - fundamental reality without interpretation
///
/// This is the core of QSpace v2. It represents quantum reality
/// without imposing any particular paradigm (qubits, CV, fields, etc.)
///
/// Different "views" (paradigms) can be layered on top to provide
/// specific interpretations and operations.
#[derive(Clone)]
pub struct QuantumSubstrate {
    /// The Hilbert space structure
    hilbert: HilbertSpace,
    /// Current quantum state
    state: QuantumState,
    /// System Hamiltonian (defines natural dynamics)
    hamiltonian: Option<Hamiltonian>,
    /// Environment/decoherence specification
    environment: Option<Environment>,
    /// Current simulation time
    time: f64,
}

/// Environment specification for open quantum systems
#[derive(Clone, Debug)]
pub struct Environment {
    /// Lindblad operators with rates
    pub lindblad_ops: Vec<(Operator, f64)>,
    /// Temperature (for thermal baths)
    pub temperature: Option<f64>,
}

impl QuantumSubstrate {
    /// Create a new quantum substrate with given Hilbert space
    pub fn new(hilbert: HilbertSpace) -> Self {
        let dim = hilbert.dimension();
        Self {
            hilbert,
            state: QuantumState::vacuum(dim),
            hamiltonian: None,
            environment: None,
            time: 0.0,
        }
    }
    
    /// Builder pattern: set the Hamiltonian
    pub fn with_hamiltonian(mut self, h: Hamiltonian) -> Self {
        self.hamiltonian = Some(h);
        self
    }
    
    /// Builder pattern: set the environment
    pub fn with_environment(mut self, env: Environment) -> Self {
        self.environment = Some(env);
        self
    }
    
    /// Builder pattern: set initial state
    pub fn with_state(mut self, state: QuantumState) -> Self {
        self.state = state;
        self
    }
    
    /// Get the Hilbert space
    pub fn hilbert(&self) -> &HilbertSpace {
        &self.hilbert
    }
    
    /// Get the current state (immutable)
    pub fn state(&self) -> &QuantumState {
        &self.state
    }
    
    /// Get mutable access to state
    pub fn state_mut(&mut self) -> &mut QuantumState {
        &mut self.state
    }
    
    /// Get the Hamiltonian
    pub fn hamiltonian(&self) -> Option<&Hamiltonian> {
        self.hamiltonian.as_ref()
    }
    
    /// Get the environment
    pub fn environment(&self) -> Option<&Environment> {
        self.environment.as_ref()
    }
    
    /// Get current time
    pub fn time(&self) -> f64 {
        self.time
    }
    
    /// Total Hilbert space dimension
    pub fn dimension(&self) -> usize {
        self.hilbert.dimension()
    }
    
    /// Number of subsystems
    pub fn num_subsystems(&self) -> usize {
        self.hilbert.num_subsystems()
    }
    
    /// Evolve the substrate for time dt
    pub fn evolve(&mut self, dt: f64) -> Result<()> {
        if let Some(h) = &self.hamiltonian {
            let evolution = if self.environment.is_some() {
                Evolution::lindblad(h, self.environment.as_ref().unwrap())
            } else {
                Evolution::unitary(h)
            };
            
            self.state = evolution.apply(&self.state, dt)?;
            self.time += dt;
        }
        Ok(())
    }
    
    /// Apply an operator to the state: ρ' = O ρ O†
    pub fn apply_operator(&mut self, op: &Operator) -> Result<()> {
        self.state = self.state.apply_operator(op)?;
        Ok(())
    }
    
    /// Compute entanglement structure
    pub fn entanglement(&self) -> EntanglementStructure {
        EntanglementStructure::compute(&self.state, &self.hilbert)
    }
    
    /// Get expectation value of an operator: Tr(O ρ)
    pub fn expectation(&self, op: &Operator) -> f64 {
        self.state.expectation(op)
    }
}

impl std::fmt::Debug for QuantumSubstrate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QuantumSubstrate")
            .field("hilbert", &self.hilbert)
            .field("dimension", &self.dimension())
            .field("time", &self.time)
            .field("has_hamiltonian", &self.hamiltonian.is_some())
            .field("has_environment", &self.environment.is_some())
            .finish()
    }
}
