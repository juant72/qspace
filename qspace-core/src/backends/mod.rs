//! Simulation backends
//!
//! This module provides various backends for quantum simulation:
//!
//! ## Local Backends (Classical Simulation)
//! - `FockBackend`: Exact simulation in truncated Fock space
//! - `SparseFockBackend`: Memory-optimized sparse matrix version
//! - `GaussianBackend`: Efficient simulation for Gaussian states
//! - `MPSBackend`: Tensor network (Matrix Product State) simulation
//!
//! ## External Backends (Cloud/Hardware)
//! - `IBMQuantumBackend`: IBM Quantum via Qiskit Runtime
//! - `BraketBackend`: Amazon Braket (IonQ, Rigetti, simulators)
//!
//! ## Utilities
//! - `BackendSelector`: Automatic backend selection
//! - `KrylovPropagator`: Efficient time evolution
//! - `parallel`: Parallelized operations

pub mod traits;
pub mod fock;
pub mod gaussian;
pub mod mps;
pub mod selector;
pub mod sparse_fock;
pub mod krylov;
pub mod parallel;
pub mod external;
pub mod tebd;
pub mod tdvp;
pub mod dmrg;
pub mod gpu;
pub mod autodiff;
pub mod symmetries;

pub use traits::{SimulationBackend, BackendInfo, QuantumState};
pub use selector::{BackendSelector, BackendType};
pub use fock::FockBackend;
pub use sparse_fock::SparseFockBackend;
pub use krylov::KrylovPropagator;
pub use tebd::{TEBDEvolver, TEBDConfig, TEBDStepResult, ising_bond, heisenberg_bond};
pub use tdvp::{TDVPEvolver, TDVPConfig, TDVPStepResult};
pub use dmrg::{DMRGSolver, DMRGConfig, DMRGResult, MPOTensor};
pub use gpu::{GPUConfig, GPUBackendType, GPUQuantumState, GPUMatrix, GPUEvolver, query_devices};
pub use autodiff::{
    DiffTensor, ComputeGraph, GradientOptimizer, VariationalOptimizer,
    ParameterShift, NaturalGradient,
};
pub use symmetries::{
    U1Charge, ZnCharge, SU2Charge, U1Sector,
    U1MPSTensor, U1MPS, SU2Tensor, U1DMRG, U1MPO, U1MPOTensor,
    heisenberg_u1_mpo,
};

// Re-export external backends
pub use external::{
    ExternalBackend,
    ExternalBackendConfig,
    QuantumCircuit,
    CircuitGate,
    JobStatus,
    JobResult,
    BackendCapabilities,
    HardwareTopology,
    IBMQuantumBackend,
    BraketBackend,
    HybridExecutor,
    VQE,
    QAOA,
    AnsatzType,
    PauliHamiltonian,
};
