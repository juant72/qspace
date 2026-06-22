//! Error types for QSpace

use thiserror::Error;

/// QSpace error type
#[derive(Error, Debug)]
pub enum Error {
    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Invalid mode: {0}")]
    InvalidMode(String),

    #[error("Invalid coupling: {0}")]
    InvalidCoupling(String),

    #[error("Mode not found: {0}")]
    ModeNotFound(String),

    #[error("Non-Gaussian system cannot use Gaussian backend")]
    NonGaussian,

    #[error("Hilbert space too large: {0} dimensions")]
    HilbertSpaceTooLarge(usize),

    #[error("Invalid configuration: {0}")]
    InvalidConfiguration(String),

    #[error("Backend error: {0}")]
    Backend(String),

    #[error("Simulation error: {0}")]
    Simulation(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}

/// Result type for QSpace operations
pub type Result<T> = std::result::Result<T, Error>;
