//! Traits for quantum views (paradigms)

use crate::substrate::QuantumSubstrate;
use crate::error::Result;

/// A quantum view - a paradigm for interacting with the substrate
///
/// Views are different "lenses" through which we can see and manipulate
/// the same underlying quantum reality. Each view provides its own
/// vocabulary and operations, but they all operate on the same substrate.
///
/// # Examples of views:
/// - **QubitView**: Sees subsystems as qubits, operations as gates
/// - **CVView**: Sees continuous variables, Gaussian operations
/// - **FieldView**: Sees quantum fields on a lattice
/// - **TensorView**: Sees the state as a tensor network
/// - **AnalogView**: Sees continuous Hamiltonian evolution
pub trait QuantumView: Sized {
    /// Create a view from a substrate
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self>;
    
    /// Get immutable reference to the underlying substrate
    fn substrate(&self) -> &QuantumSubstrate;
    
    /// Get mutable reference to the underlying substrate
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate;
    
    /// Consume the view and return the substrate
    fn into_substrate(self) -> QuantumSubstrate;
    
    /// Name of this paradigm
    fn paradigm_name(&self) -> &'static str;
    
    /// Check if this view is compatible with the substrate
    fn is_compatible(substrate: &QuantumSubstrate) -> bool;
    
    /// Convert to a different view (if compatible)
    fn convert_to<V: QuantumView>(self) -> Result<V> {
        V::from_substrate(self.into_substrate())
    }
}

/// Marker trait for views that support discrete operations (gates)
pub trait DiscreteOperations: QuantumView {
    /// Apply a named operation
    fn apply_operation(&mut self, name: &str, targets: &[usize]) -> Result<()>;
}

/// Marker trait for views that support continuous evolution
pub trait ContinuousEvolution: QuantumView {
    /// Evolve for a given time
    fn evolve(&mut self, time: f64) -> Result<()>;
    
    /// Evolve to ground state (adiabatic)
    fn evolve_to_ground_state(&mut self, tolerance: f64) -> Result<()>;
}

/// Marker trait for views that support measurement
pub trait Measurable: QuantumView {
    /// Measurement outcome type
    type Outcome;
    
    /// Perform a measurement
    fn measure(&mut self, targets: &[usize]) -> Result<Self::Outcome>;
    
    /// Get expectation value without collapsing
    fn expectation(&self, observable: &str, targets: &[usize]) -> Result<f64>;
}
