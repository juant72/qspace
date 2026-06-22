//! Backend traits

use crate::ir::{InitialState, Observable};
use crate::error::Result;
use ndarray::{Array1, Array2};
use num_complex::Complex64;

/// Common interface for simulation backends
pub trait SimulationBackend {
    /// Initialize the quantum state
    fn initialize(&mut self, initial: &InitialState) -> Result<()>;

    /// Evolve the state by one time step
    fn step(&mut self, dt: f64) -> Result<()>;

    /// Compute an observable
    fn observe(&self, observable: &Observable) -> Result<f64>;

    /// Get the current quantum state (if representable)
    fn get_state(&self) -> Option<&QuantumState>;

    /// Get backend information
    fn info(&self) -> BackendInfo;
}

/// Quantum state representation
#[derive(Debug, Clone)]
pub enum QuantumState {
    /// Pure state as state vector
    StateVector(Array1<Complex64>),
    /// Mixed state as density matrix
    DensityMatrix(Array2<Complex64>),
    /// Gaussian state (means + covariance)
    Gaussian {
        means: Array1<Complex64>,
        covariance: Array2<f64>,
    },
}

/// Information about a backend
#[derive(Debug, Clone)]
pub struct BackendInfo {
    /// Backend name
    pub name: String,
    /// Hilbert space dimension
    pub dimension: usize,
    /// Memory usage in bytes
    pub memory_bytes: usize,
    /// Whether GPU is being used
    pub uses_gpu: bool,
}
