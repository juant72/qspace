//! Physics engine

pub mod hamiltonian;
pub mod lindblad;
pub mod operators;
pub mod measurement;
pub mod error_mitigation;
pub mod qec;
pub mod floquet;
pub mod stochastic;
pub mod topological;
pub mod heom;
pub mod bloch_redfield;
pub mod optimal_control;

pub use hamiltonian::{HamiltonianBuilder, HamiltonianTerm};
pub use lindblad::LindbladSolver;
pub use measurement::{QuantumMeasurement, MeasurementResult};
pub use error_mitigation::{
    ZNEMitigator, ZNEConfig, ExtrapolationMethod,
    ReadoutMitigator, ErrorMitigationPipeline,
    PECMitigator, PECConfig, PauliOp,
    DynamicalDecoupling, DDConfig, DDSequence, DDPulse,
};
pub use qec::{
    RepetitionCode, RepetitionCodeType, SurfaceCode,
    LogicalQubit, QECCodeType, Stabilizer, PauliType,
};
pub use floquet::{FloquetSolver, FloquetConfig, FloquetMode, FloquetMagnus};
pub use stochastic::{
    QuantumJumpSolver, StochasticConfig, TrajectoryResult, EnsembleResult,
    StochasticSchrodinger,
};
pub use topological::{
    KitaevChain, ToricCode, ChernNumber, HaldaneModel,
};
pub use heom::{
    HEOMSolver, HEOMConfig, DrudeLorentzBath, SpinBosonHEOM,
    HierarchyIndex, AuxiliaryDensityOperator,
};
pub use bloch_redfield::{
    BlochRedfieldSolver, BlochRedfieldConfig, SpectralDensity,
};
pub use optimal_control::{
    GRAPEOptimizer, KrotovOptimizer, CRABOptimizer,
    OptimalControlConfig, OptimalControlResult,
};
