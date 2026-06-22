//! Hilbert space analyzer

use super::QSpace;

/// Analysis of a quantum space
#[derive(Debug, Clone)]
pub struct HilbertAnalysis {
    /// Total Hilbert space dimension
    pub total_dimension: usize,
    /// Dimension of each mode
    pub mode_dimensions: Vec<(String, usize)>,
    /// Estimated memory in bytes
    pub estimated_memory_bytes: usize,
    /// Recommended backend
    pub recommended_backend: RecommendedBackend,
    /// Warnings about simulation limits
    pub warnings: Vec<String>,
}

/// Recommended simulation backend
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RecommendedBackend {
    /// Gaussian backend (covariance matrix)
    Gaussian,
    /// Exact Fock space simulation
    Fock,
    /// Matrix Product State
    MPS,
    /// Too large for classical simulation
    TooLarge,
}

impl QSpace {
    /// Analyze the Hilbert space structure
    pub fn analyze(&self) -> HilbertAnalysis {
        let mut total_dim = 1usize;
        let mut mode_dims = Vec::new();

        for mode in &self.modes {
            let dim = mode.dimension();
            mode_dims.push((mode.name().to_string(), dim));
            total_dim = total_dim.saturating_mul(dim);
        }

        // Memory: Complex<f64> = 16 bytes per amplitude
        // For density matrix: dim² amplitudes
        let memory = total_dim.saturating_mul(total_dim).saturating_mul(16);

        let backend = self.select_backend(total_dim);
        let warnings = self.check_limits(total_dim);

        HilbertAnalysis {
            total_dimension: total_dim,
            mode_dimensions: mode_dims,
            estimated_memory_bytes: memory,
            recommended_backend: backend,
            warnings,
        }
    }

    fn select_backend(&self, total_dim: usize) -> RecommendedBackend {
        // If Gaussian (no Kerr), use Gaussian backend
        if self.is_gaussian() {
            return RecommendedBackend::Gaussian;
        }

        // If small enough, use exact Fock
        if total_dim <= 10_000 {
            return RecommendedBackend::Fock;
        }

        // If 1D structure, consider MPS
        if self.is_1d_chain() && total_dim <= 1_000_000 {
            return RecommendedBackend::MPS;
        }

        // Too large
        RecommendedBackend::TooLarge
    }

    fn check_limits(&self, total_dim: usize) -> Vec<String> {
        let mut warnings = Vec::new();

        if total_dim > 1_000_000 {
            warnings.push(format!(
                "Hilbert space dimension {} exceeds 10^6. Exact simulation may be slow or impossible.",
                total_dim
            ));
        }

        if total_dim > 1_000_000_000 {
            warnings.push(
                "Hilbert space dimension exceeds 10^9. Classical simulation is not feasible.".to_string()
            );
        }

        let memory_gb = (total_dim * total_dim * 16) as f64 / 1e9;
        if memory_gb > 16.0 {
            warnings.push(format!(
                "Estimated memory {:.1} GB exceeds typical workstation RAM.",
                memory_gb
            ));
        }

        warnings
    }

    fn is_1d_chain(&self) -> bool {
        // Check if couplings form a 1D chain structure
        // Simplified: assume 1D if all couplings are nearest-neighbor
        // TODO: implement proper graph analysis
        true
    }
}
