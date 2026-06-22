//! Quantum Views - Different paradigms for interacting with the substrate
//!
//! A View is a "lens" through which we see and interact with the quantum substrate.
//! Each view imposes a particular interpretation (qubits, CV, fields, etc.)
//! but they all operate on the same underlying reality.
//!
//! ## Available Paradigms
//!
//! - **QubitView**: Discrete quantum computing (gates, circuits)
//! - **AnalogView**: Continuous Hamiltonian evolution
//! - **CVView**: Continuous variables (Gaussian operations, photonics)
//! - **TensorView**: Tensor networks (MPS, entanglement structure)
//! - **FieldView**: Quantum fields on a lattice (condensed matter, QFT)
//! - **GeometryView**: Emergent spacetime from entanglement (holography)

pub mod qubit;
pub mod analog;
pub mod cv;
pub mod tensor;
pub mod field;
pub mod geometry;
pub mod traits;

pub use traits::{QuantumView, ContinuousEvolution, DiscreteOperations, Measurable};
pub use qubit::{QubitView, Gate};
pub use analog::AnalogView;
pub use cv::{CVView, GaussianOp, CVState};
pub use tensor::{TensorView, TensorOp};
pub use field::{FieldView, FieldOp, LatticeGeometry};
pub use geometry::{GeometryView, EmergentGeometry};
