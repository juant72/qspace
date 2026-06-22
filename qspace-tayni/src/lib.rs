//! TAYNI integration for QSpace
//!
//! This crate provides the bridge between TAYNI quantum programs
//! and the QSpace simulation substrate, allowing quantum programs
//! to run on simulated quantum hardware with realistic noise.

pub mod executor;

pub use executor::{
    TayniExecutor, 
    TayniProgram, 
    ExecutionResult,
    Gate,
    TwoQubitGate,
    Instruction,
};
