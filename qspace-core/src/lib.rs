//! QSpace Core Library
//!
//! A universal quantum substrate for simulating quantum reality.
//!
//! ## Architecture (v2)
//!
//! QSpace is built on three layers:
//!
//! 1. **Substrate** - The fundamental quantum reality (Hilbert space, states, Hamiltonians)
//! 2. **Views** - Different paradigms for interacting with the substrate (Qubit, Analog, CV, etc.)
//! 3. **Backends** - Execution engines (classical simulation, QPU, etc.)
//!
//! The key insight: **qubits are not fundamental**. They are one way of viewing
//! quantum reality. The substrate is paradigm-agnostic.

pub mod ir;
pub mod backends;
pub mod physics;
pub mod devices;
pub mod units;
pub mod error;
pub mod substrate;
pub mod views;
pub mod benchmarks;
pub mod visualization;
pub mod cli;
pub mod virtual_qpu;

pub use error::{Error, Result};
pub use ir::QSpace;

// Re-export substrate types
pub use substrate::{
    QuantumSubstrate,
    HilbertSpace,
    QuantumState,
    Hamiltonian,
    Operator,
    EntanglementStructure,
};

// Re-export views
pub use views::{
    QuantumView,
    QubitView,
    Gate,
    AnalogView,
    CVView,
    GaussianOp,
    CVState,
    TensorView,
    TensorOp,
    FieldView,
    FieldOp,
    GeometryView,
    EmergentGeometry,
};
