//! Automatic backend selection
//!
//! Analyzes QSpace properties to select the optimal simulation backend.

use crate::ir::QSpace;
use crate::error::Result;
use super::traits::SimulationBackend;
use super::fock::FockBackend;
use super::gaussian::GaussianBackend;
use super::mps::MPSBackend;

/// Backend types available
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendType {
    /// Exact Fock space simulation
    Fock,
    /// Gaussian state simulation (covariance matrix)
    Gaussian,
    /// Matrix Product State for 1D systems
    MPS,
    /// Automatic selection based on system properties
    Auto,
}

impl std::fmt::Display for BackendType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendType::Fock => write!(f, "Fock"),
            BackendType::Gaussian => write!(f, "Gaussian"),
            BackendType::MPS => write!(f, "MPS"),
            BackendType::Auto => write!(f, "Auto"),
        }
    }
}

impl std::str::FromStr for BackendType {
    type Err = String;
    
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "fock" | "exact" => Ok(BackendType::Fock),
            "gaussian" | "gauss" => Ok(BackendType::Gaussian),
            "mps" | "tensor" => Ok(BackendType::MPS),
            "auto" | "automatic" => Ok(BackendType::Auto),
            _ => Err(format!("Unknown backend: {}", s)),
        }
    }
}

/// Backend selector with automatic optimization
pub struct BackendSelector;

impl BackendSelector {
    /// Analyze space and recommend optimal backend
    pub fn recommend(space: &QSpace) -> BackendType {
        let analysis = space.analyze();
        let dim = analysis.total_dimension;
        let n_modes = space.modes.len();
        
        // Check if system is Gaussian (no nonlinearities)
        if space.is_gaussian() {
            // Gaussian backend is efficient for any number of modes
            // if there are no Kerr or other nonlinear terms
            return BackendType::Gaussian;
        }
        
        // For small systems, Fock is exact and fast
        if dim <= 1000 {
            return BackendType::Fock;
        }
        
        // For 1D chains with limited entanglement, MPS is efficient
        if Self::is_1d_chain(space) && n_modes >= 4 {
            return BackendType::MPS;
        }
        
        // For medium systems, still use Fock if memory allows
        if dim <= 10000 {
            return BackendType::Fock;
        }
        
        // For large systems, try MPS
        if n_modes >= 3 {
            return BackendType::MPS;
        }
        
        // Default to Fock with warning
        BackendType::Fock
    }
    
    /// Check if the system has 1D chain topology
    fn is_1d_chain(space: &QSpace) -> bool {
        // Check if couplings only connect nearest neighbors
        let n_modes = space.modes.len();
        if n_modes < 2 {
            return true;
        }
        
        // Build adjacency from couplings
        let mut adjacency = vec![vec![false; n_modes]; n_modes];
        
        for coupling in &space.couplings {
            let modes = coupling.mode_names();
            if modes.len() == 2 {
                if let (Some(i), Some(j)) = (
                    space.modes.iter().position(|m| m.name() == modes[0]),
                    space.modes.iter().position(|m| m.name() == modes[1]),
                ) {
                    adjacency[i][j] = true;
                    adjacency[j][i] = true;
                }
            }
        }
        
        // Check if it's a chain: each node has at most 2 neighbors
        for i in 0..n_modes {
            let neighbors: usize = adjacency[i].iter().filter(|&&x| x).count();
            if neighbors > 2 {
                return false;
            }
        }
        
        true
    }
    
    /// Create the recommended backend
    pub fn create(space: &QSpace, backend_type: BackendType) -> Result<Box<dyn SimulationBackend>> {
        let actual_type = if backend_type == BackendType::Auto {
            Self::recommend(space)
        } else {
            backend_type
        };
        
        match actual_type {
            BackendType::Fock => {
                let backend = FockBackend::new(space)?;
                Ok(Box::new(backend))
            }
            BackendType::Gaussian => {
                match GaussianBackend::new(space) {
                    Ok(backend) => Ok(Box::new(backend)),
                    Err(_) => {
                        // Fall back to Fock if Gaussian fails (non-Gaussian system)
                        let backend = FockBackend::new(space)?;
                        Ok(Box::new(backend))
                    }
                }
            }
            BackendType::MPS => {
                let backend = MPSBackend::new(space)?;
                Ok(Box::new(backend))
            }
            BackendType::Auto => unreachable!(),
        }
    }
    
    /// Get description of why a backend was chosen
    pub fn explain(space: &QSpace) -> String {
        let analysis = space.analyze();
        let dim = analysis.total_dimension;
        let recommended = Self::recommend(space);
        
        match recommended {
            BackendType::Gaussian => {
                format!(
                    "Gaussian backend selected: System has {} modes with no nonlinear terms. \
                     Covariance matrix simulation scales as O(N²) instead of O(2^N).",
                    space.modes.len()
                )
            }
            BackendType::Fock => {
                format!(
                    "Fock backend selected: Hilbert space dimension {} is manageable for exact simulation. \
                     Memory usage: ~{} KB.",
                    dim,
                    dim * dim * 16 / 1024
                )
            }
            BackendType::MPS => {
                format!(
                    "MPS backend selected: System has {} modes in 1D chain topology. \
                     Tensor network simulation avoids exponential scaling.",
                    space.modes.len()
                )
            }
            BackendType::Auto => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::Mode;
    use crate::units::Frequency;
    
    #[test]
    fn test_small_system_uses_fock() {
        let mut space = QSpace::new("test");
        space.add_mode(Mode::bosonic("a", 5, Frequency::ghz(5.0)));
        space.add_mode(Mode::Spin {
            name: "b".to_string(),
            spin: crate::ir::Spin::half(),
            frequency: Frequency::ghz(5.0),
        });
        // Add a Jaynes-Cummings coupling to make it non-Gaussian
        space.add_coupling(crate::ir::Coupling::dipole("a", "b", Frequency::mhz(100.0)));
        
        assert_eq!(BackendSelector::recommend(&space), BackendType::Fock);
    }
    
    #[test]
    fn test_gaussian_system() {
        let mut space = QSpace::new("test");
        space.add_mode(Mode::bosonic("a", 10, Frequency::ghz(5.0)));
        space.add_mode(Mode::bosonic("b", 10, Frequency::ghz(5.0)));
        // No Kerr terms, so it's Gaussian
        
        assert_eq!(BackendSelector::recommend(&space), BackendType::Gaussian);
    }
}
