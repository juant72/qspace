//! External Backend Adapters
//!
//! This module provides adapters to connect QSpace with external quantum
//! hardware and cloud services. Each adapter translates QSpace operations
//! to the native format of the target platform.
//!
//! ## Supported Platforms
//!
//! - **IBM Quantum**: Via Qiskit Runtime (REST API)
//! - **Amazon Braket**: AWS quantum computing service (IonQ, Rigetti, OQC)
//!
//! ## Hybrid Algorithms
//!
//! - **VQE**: Variational Quantum Eigensolver
//! - **QAOA**: Quantum Approximate Optimization Algorithm
//!
//! ## Architecture
//!
//! ```text
//! QSpace View (QubitView, AnalogView, etc.)
//!       │
//!       ▼
//! ExternalBackend trait
//!       │
//!       ├── IBMQuantumBackend
//!       ├── BraketBackend
//!       └── HybridExecutor (VQE, QAOA)
//! ```

pub mod ibm;
pub mod braket;
pub mod common;
pub mod hybrid;

pub use common::{
    ExternalBackend,
    ExternalBackendConfig,
    JobStatus,
    JobResult,
    QuantumCircuit,
    CircuitGate,
    BackendCapabilities,
    HardwareTopology,
};

pub use ibm::IBMQuantumBackend;
pub use braket::BraketBackend;
pub use hybrid::{
    HybridExecutor,
    ParameterizedCircuit,
    ParameterBinding,
    CostFunction,
    ExpectationValue,
    PauliHamiltonian,
    OptimizationResult,
    VQE,
    QAOA,
    AnsatzType,
};
