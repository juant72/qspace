//! Intermediate Representation for QSpace
//!
//! Defines the data structures that represent a quantum world.

mod space;
mod mode;
mod coupling;
mod environment;
mod device;
mod evolution;
mod observable;
mod analyzer;

pub use space::{QSpace, InitialState, ModeState};
pub use mode::{Mode, Spin};
pub use coupling::{Coupling, CouplingType};
pub use environment::{Environment, Bath, BathType, SpectralDensity};
pub use device::{Device, DeviceType};
pub use evolution::{Evolution, EvolutionMethod, VariationalAnsatz};
pub use observable::{Observable, EntanglementMeasure};
pub use analyzer::{HilbertAnalysis, RecommendedBackend};
