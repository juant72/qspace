//! Hamiltonian construction

use crate::ir::{QSpace, CouplingType};

/// Builder for system Hamiltonians
pub struct HamiltonianBuilder {
    terms: Vec<HamiltonianTerm>,
}

/// A term in the Hamiltonian
#[derive(Debug, Clone)]
pub enum HamiltonianTerm {
    /// Mode energy: ω a†a
    ModeEnergy { mode_idx: usize, frequency: f64 },
    /// Hopping: J(a†b + ab†)
    Hopping { mode_a: usize, mode_b: usize, strength: f64 },
    /// Jaynes-Cummings: g(a†σ⁻ + aσ⁺)
    JaynesCummings { bosonic: usize, spin: usize, strength: f64 },
    /// Kerr: K a†a†aa
    Kerr { mode: usize, strength: f64 },
    /// Cross-Kerr: χ a†a b†b
    CrossKerr { mode_a: usize, mode_b: usize, strength: f64 },
}

impl HamiltonianBuilder {
    /// Create a new builder
    pub fn new() -> Self {
        Self { terms: Vec::new() }
    }

    /// Build from a QSpace definition
    pub fn from_qspace(space: &QSpace) -> Self {
        let mut builder = Self::new();

        // Add mode energies
        for (i, mode) in space.modes.iter().enumerate() {
            if let Some(freq) = mode.frequency() {
                builder.terms.push(HamiltonianTerm::ModeEnergy {
                    mode_idx: i,
                    frequency: freq.to_hz(),
                });
            }
        }

        // Add couplings
        for coupling in &space.couplings {
            // Find mode indices
            let mode_indices: Vec<usize> = coupling.modes.iter()
                .filter_map(|name| {
                    space.modes.iter().position(|m| m.name() == name)
                })
                .collect();

            if mode_indices.len() < 2 {
                continue; // Skip invalid couplings
            }

            let strength = coupling.strength.to_hz();

            match coupling.coupling_type {
                CouplingType::Dipole => {
                    builder.terms.push(HamiltonianTerm::JaynesCummings {
                        bosonic: mode_indices[0],
                        spin: mode_indices[1],
                        strength,
                    });
                }
                CouplingType::Hopping | CouplingType::Forster => {
                    builder.terms.push(HamiltonianTerm::Hopping {
                        mode_a: mode_indices[0],
                        mode_b: mode_indices[1],
                        strength,
                    });
                }
                CouplingType::Kerr => {
                    builder.terms.push(HamiltonianTerm::Kerr {
                        mode: mode_indices[0],
                        strength,
                    });
                }
                CouplingType::CrossKerr => {
                    builder.terms.push(HamiltonianTerm::CrossKerr {
                        mode_a: mode_indices[0],
                        mode_b: mode_indices[1],
                        strength,
                    });
                }
                _ => {
                    // TODO: Implement other coupling types
                }
            }
        }

        builder
    }

    /// Get the Hamiltonian terms
    pub fn terms(&self) -> &[HamiltonianTerm] {
        &self.terms
    }
}

impl Default for HamiltonianBuilder {
    fn default() -> Self {
        Self::new()
    }
}
