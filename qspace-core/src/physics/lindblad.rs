//! Lindblad master equation solver

use crate::ir::{QSpace, Environment, BathType};

/// Lindblad master equation solver
pub struct LindbladSolver {
    /// Jump operators with rates
    jump_operators: Vec<JumpOperator>,
}

/// A jump operator L with rate γ
#[derive(Debug, Clone)]
pub struct JumpOperator {
    /// Mode index this operator acts on
    pub mode_idx: usize,
    /// Type of jump
    pub jump_type: JumpType,
    /// Rate (already includes sqrt)
    pub rate: f64,
}

/// Types of jump operators
#[derive(Debug, Clone)]
pub enum JumpType {
    /// Annihilation: sqrt(γ(n̄+1)) a
    Annihilation,
    /// Creation: sqrt(γn̄) a†
    Creation,
    /// Sigma minus: sqrt(γ) σ⁻
    SigmaMinus,
    /// Dephasing: sqrt(γ) σz
    Dephasing,
}

impl LindbladSolver {
    /// Create from environment specification
    pub fn from_environment(env: &Environment, space: &QSpace) -> Self {
        let mut jumps = Vec::new();

        for bath in &env.baths {
            // Find mode index
            let mode_idx = match space.modes.iter().position(|m| m.name() == bath.mode) {
                Some(idx) => idx,
                None => continue,
            };

            match &bath.bath_type {
                BathType::Thermal { n_th, kappa } => {
                    let kappa_hz = kappa.to_hz();
                    
                    // Loss: sqrt(κ(n̄+1)) a
                    jumps.push(JumpOperator {
                        mode_idx,
                        jump_type: JumpType::Annihilation,
                        rate: (kappa_hz * (n_th + 1.0)).sqrt(),
                    });

                    // Gain: sqrt(κn̄) a†
                    if *n_th > 1e-10 {
                        jumps.push(JumpOperator {
                            mode_idx,
                            jump_type: JumpType::Creation,
                            rate: (kappa_hz * n_th).sqrt(),
                        });
                    }
                }
                BathType::Decay { gamma } => {
                    jumps.push(JumpOperator {
                        mode_idx,
                        jump_type: JumpType::SigmaMinus,
                        rate: gamma.to_hz().sqrt(),
                    });
                }
                BathType::Dephasing { gamma_phi } => {
                    jumps.push(JumpOperator {
                        mode_idx,
                        jump_type: JumpType::Dephasing,
                        rate: gamma_phi.to_hz().sqrt(),
                    });
                }
                BathType::PhononBath { .. } => {
                    // TODO: Implement structured bath (requires HEOM)
                }
            }
        }

        Self { jump_operators: jumps }
    }

    /// Get jump operators
    pub fn jump_operators(&self) -> &[JumpOperator] {
        &self.jump_operators
    }
}
