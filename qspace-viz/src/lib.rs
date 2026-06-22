//! QSpace Visualization Server
//!
//! Provides a web-based visualization interface for quantum simulations,
//! including Wigner functions, state evolution, and entanglement maps.

pub mod wigner;
pub mod server;
pub mod render;
pub mod api;
pub mod entanglement;
pub mod geometry;

pub use server::VizServer;
pub use wigner::WignerCalculator;
pub use render::ColorMap;
pub use entanglement::{EntanglementCalculator, EntanglementAnalysis};
pub use geometry::{GeometryCalculator, EmergentGeometry};
