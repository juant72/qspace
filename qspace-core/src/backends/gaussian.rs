//! Gaussian state backend
//!
//! Efficient simulation for Gaussian states (coherent, squeezed, thermal)
//! using covariance matrix representation.

use super::traits::{SimulationBackend, BackendInfo, QuantumState};
use crate::ir::{QSpace, InitialState, ModeState, Observable};
use crate::physics::HamiltonianBuilder;
use crate::error::{Error, Result};
use ndarray::{Array1, Array2};
use num_complex::Complex64;

/// Gaussian state simulation using covariance matrix
/// 
/// For N modes, we track:
/// - means: N complex numbers ⟨a_i⟩
/// - covariance: 2N × 2N real matrix for quadratures (x, p)
pub struct GaussianBackend {
    /// Number of modes
    n_modes: usize,
    /// Mode names
    mode_names: Vec<String>,
    /// Mean values ⟨a_i⟩ for each mode
    means: Array1<Complex64>,
    /// Covariance matrix in (x1, p1, x2, p2, ...) ordering
    /// σ_ij = ⟨{Δr_i, Δr_j}⟩/2 where r = (x1, p1, x2, p2, ...)
    covariance: Array2<f64>,
    /// Drift matrix A for linear dynamics: d⟨a⟩/dt = A⟨a⟩
    drift: Array2<Complex64>,
    /// Diffusion matrix D for covariance: dσ/dt = Mσ + σM^T + D
    diffusion: Array2<f64>,
    /// Matrix M for covariance evolution
    cov_drift: Array2<f64>,
    /// Mode frequencies (for observables)
    frequencies: Vec<f64>,
}

impl GaussianBackend {
    /// Create a new Gaussian backend
    pub fn new(space: &QSpace) -> Result<Self> {
        // Check if system is Gaussian (no Kerr nonlinearities)
        if !space.is_gaussian() {
            return Err(Error::NonGaussian);
        }

        let n_modes = space.modes.len();
        let mode_names: Vec<String> = space.modes.iter().map(|m| m.name().to_string()).collect();
        let frequencies: Vec<f64> = space.modes.iter()
            .map(|m| m.frequency().map(|f| f.to_hz()).unwrap_or(0.0))
            .collect();

        // Build drift matrix from Hamiltonian
        let (drift, cov_drift, diffusion) = build_gaussian_dynamics(space, n_modes);

        Ok(Self {
            n_modes,
            mode_names,
            means: Array1::zeros(n_modes),
            covariance: Array2::eye(2 * n_modes) * 0.5, // Vacuum covariance
            drift,
            diffusion,
            cov_drift,
            frequencies,
        })
    }

    /// Get mode index by name
    fn mode_index(&self, name: &str) -> Option<usize> {
        self.mode_names.iter().position(|n| n == name)
    }
}

impl SimulationBackend for GaussianBackend {
    fn initialize(&mut self, initial: &InitialState) -> Result<()> {
        // Reset to vacuum
        self.means.fill(Complex64::new(0.0, 0.0));
        self.covariance = Array2::eye(2 * self.n_modes) * 0.5;
        
        for (mode_name, mode_state) in &initial.mode_states {
            if let Some(mode_idx) = self.mode_index(mode_name) {
                match mode_state {
                    ModeState::Vacuum | ModeState::Ground => {
                        // Already vacuum
                    }
                    ModeState::Coherent(alpha) => {
                        // Coherent state: ⟨a⟩ = α, covariance = vacuum
                        self.means[mode_idx] = *alpha;
                    }
                    ModeState::Thermal(n_bar) => {
                        // Thermal state: ⟨a⟩ = 0, covariance = (n̄ + 0.5) I
                        let var = n_bar + 0.5;
                        self.covariance[[2 * mode_idx, 2 * mode_idx]] = var;
                        self.covariance[[2 * mode_idx + 1, 2 * mode_idx + 1]] = var;
                    }
                    ModeState::Fock(n) => {
                        // Fock states are not Gaussian, but |0⟩ and |1⟩ can be approximated
                        if *n == 0 {
                            // Vacuum - already set
                        } else {
                            // Approximate as thermal with n̄ = n
                            let var = *n as f64 + 0.5;
                            self.covariance[[2 * mode_idx, 2 * mode_idx]] = var;
                            self.covariance[[2 * mode_idx + 1, 2 * mode_idx + 1]] = var;
                        }
                    }
                    ModeState::Excited => {
                        // For spin-1/2, this is not Gaussian
                        // Approximate as n̄ = 1
                        let var = 1.5;
                        self.covariance[[2 * mode_idx, 2 * mode_idx]] = var;
                        self.covariance[[2 * mode_idx + 1, 2 * mode_idx + 1]] = var;
                    }
                    _ => {}
                }
            }
        }
        
        Ok(())
    }

    fn step(&mut self, dt: f64) -> Result<()> {
        // Evolution of means: d⟨a⟩/dt = A⟨a⟩
        // Using RK4
        let k1 = self.drift.dot(&self.means);
        let means_temp = &self.means + &(&k1 * (dt / 2.0));
        let k2 = self.drift.dot(&means_temp);
        let means_temp = &self.means + &(&k2 * (dt / 2.0));
        let k3 = self.drift.dot(&means_temp);
        let means_temp = &self.means + &(&k3 * dt);
        let k4 = self.drift.dot(&means_temp);
        
        self.means = &self.means + &((&k1 + &(&k2 * 2.0) + &(&k3 * 2.0) + &k4) * (dt / 6.0));
        
        // Evolution of covariance: dσ/dt = Mσ + σM^T + D
        // Using Euler (covariance evolution is more stable)
        let dsigma = self.cov_drift.dot(&self.covariance) 
                   + self.covariance.dot(&self.cov_drift.t())
                   + &self.diffusion;
        self.covariance = &self.covariance + &(dsigma * dt);
        
        // Ensure symmetry
        self.covariance = (&self.covariance + &self.covariance.t()) * 0.5;
        
        Ok(())
    }

    fn observe(&self, observable: &Observable) -> Result<f64> {
        match observable {
            Observable::PhotonNumber { mode } => {
                if let Some(mode_idx) = self.mode_index(mode) {
                    // ⟨n⟩ = |⟨a⟩|² + ⟨Δa†Δa⟩
                    // For Gaussian: ⟨Δa†Δa⟩ = (σ_xx + σ_pp)/2 - 1/2
                    let mean_sq = self.means[mode_idx].norm_sqr();
                    let var_x = self.covariance[[2 * mode_idx, 2 * mode_idx]];
                    let var_p = self.covariance[[2 * mode_idx + 1, 2 * mode_idx + 1]];
                    let fluctuations = (var_x + var_p) / 2.0 - 0.5;
                    Ok(mean_sq + fluctuations.max(0.0))
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            Observable::Population { mode } => {
                // Same as photon number for bosonic modes
                self.observe(&Observable::PhotonNumber { mode: mode.clone() })
            }
            Observable::Purity => {
                // For Gaussian states: Tr(ρ²) = 1/√(det(2σ))
                // For N modes: purity = 1/(2^N √det(σ))
                let det = determinant_2x2_blocks(&self.covariance, self.n_modes);
                if det > 0.0 {
                    let purity = 1.0 / (2.0_f64.powi(self.n_modes as i32) * det.sqrt());
                    Ok(purity.min(1.0))
                } else {
                    Ok(1.0)
                }
            }
            Observable::Energy => {
                // E = Σ ω_i ⟨n_i⟩
                let mut energy = 0.0;
                for i in 0..self.n_modes {
                    let n = self.means[i].norm_sqr() 
                          + (self.covariance[[2*i, 2*i]] + self.covariance[[2*i+1, 2*i+1]]) / 2.0 
                          - 0.5;
                    energy += self.frequencies[i] * n.max(0.0);
                }
                Ok(energy)
            }
            _ => Ok(0.0)
        }
    }

    fn get_state(&self) -> Option<&QuantumState> {
        None
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "Gaussian".to_string(),
            dimension: self.n_modes,
            memory_bytes: self.means.len() * 16 + self.covariance.len() * 8,
            uses_gpu: false,
        }
    }
}

/// Build Gaussian dynamics matrices from QSpace
fn build_gaussian_dynamics(space: &QSpace, n_modes: usize) -> (Array2<Complex64>, Array2<f64>, Array2<f64>) {
    let mut drift = Array2::zeros((n_modes, n_modes));
    let mut cov_drift = Array2::zeros((2 * n_modes, 2 * n_modes));
    let mut diffusion = Array2::zeros((2 * n_modes, 2 * n_modes));
    
    // Mode frequencies contribute to drift: d⟨a⟩/dt = -iω⟨a⟩
    for (i, mode) in space.modes.iter().enumerate() {
        if let Some(freq) = mode.frequency() {
            let omega = freq.to_angular(); // 2πν
            drift[[i, i]] = Complex64::new(0.0, -omega);
            
            // Covariance drift for free evolution
            // In (x, p) basis: dx/dt = ωp, dp/dt = -ωx
            cov_drift[[2*i, 2*i + 1]] = omega;
            cov_drift[[2*i + 1, 2*i]] = -omega;
        }
    }
    
    // Couplings (hopping type only for Gaussian)
    let builder = HamiltonianBuilder::from_qspace(space);
    for term in builder.terms() {
        if let crate::physics::HamiltonianTerm::Hopping { mode_a, mode_b, strength } = term {
            // Hopping: J(a†b + ab†) contributes to drift
            let j = *strength * 2.0 * std::f64::consts::PI; // Convert to angular
            drift[[*mode_a, *mode_b]] += Complex64::new(0.0, -j);
            drift[[*mode_b, *mode_a]] += Complex64::new(0.0, -j);
            
            // Covariance coupling
            cov_drift[[2 * mode_a, 2 * mode_b]] += j;
            cov_drift[[2 * mode_b, 2 * mode_a]] += j;
            cov_drift[[2 * mode_a + 1, 2 * mode_b + 1]] += j;
            cov_drift[[2 * mode_b + 1, 2 * mode_a + 1]] += j;
        }
    }
    
    // Environment (loss and thermal noise)
    if let Some(env) = &space.environment {
        for bath in &env.baths {
            if let Some(mode_idx) = space.modes.iter().position(|m| m.name() == bath.mode) {
                match &bath.bath_type {
                    crate::ir::BathType::Thermal { n_th, kappa } => {
                        let k = kappa.to_hz() * 2.0 * std::f64::consts::PI;
                        
                        // Drift: adds -κ/2 to diagonal
                        drift[[mode_idx, mode_idx]] += Complex64::new(-k / 2.0, 0.0);
                        
                        // Covariance drift
                        cov_drift[[2 * mode_idx, 2 * mode_idx]] -= k;
                        cov_drift[[2 * mode_idx + 1, 2 * mode_idx + 1]] -= k;
                        
                        // Diffusion: D = κ(n̄ + 1/2)
                        let d = k * (n_th + 0.5);
                        diffusion[[2 * mode_idx, 2 * mode_idx]] = d;
                        diffusion[[2 * mode_idx + 1, 2 * mode_idx + 1]] = d;
                    }
                    crate::ir::BathType::Decay { gamma } => {
                        let g = gamma.to_hz() * 2.0 * std::f64::consts::PI;
                        drift[[mode_idx, mode_idx]] += Complex64::new(-g / 2.0, 0.0);
                        cov_drift[[2 * mode_idx, 2 * mode_idx]] -= g;
                        cov_drift[[2 * mode_idx + 1, 2 * mode_idx + 1]] -= g;
                        diffusion[[2 * mode_idx, 2 * mode_idx]] = g * 0.5;
                        diffusion[[2 * mode_idx + 1, 2 * mode_idx + 1]] = g * 0.5;
                    }
                    _ => {}
                }
            }
        }
    }
    
    (drift, cov_drift, diffusion)
}

/// Compute determinant of covariance matrix using 2x2 block structure
fn determinant_2x2_blocks(sigma: &Array2<f64>, n_modes: usize) -> f64 {
    // For single mode: det = σ_xx * σ_pp - σ_xp²
    // For multiple modes, use full determinant (simplified here)
    if n_modes == 1 {
        sigma[[0, 0]] * sigma[[1, 1]] - sigma[[0, 1]] * sigma[[1, 0]]
    } else {
        // Approximate: product of 2x2 block determinants
        let mut det = 1.0;
        for i in 0..n_modes {
            let block_det = sigma[[2*i, 2*i]] * sigma[[2*i+1, 2*i+1]] 
                          - sigma[[2*i, 2*i+1]] * sigma[[2*i+1, 2*i]];
            det *= block_det.max(1e-10);
        }
        det
    }
}
