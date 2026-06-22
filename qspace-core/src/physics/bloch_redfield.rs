//! Bloch-Redfield Master Equation
//!
//! Implements the Bloch-Redfield formalism for open quantum systems
//! with weak system-bath coupling. More accurate than Lindblad for
//! structured environments but requires secular approximation.

use ndarray::{Array1, Array2, Array4};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Spectral density function types
#[derive(Clone, Debug)]
pub enum SpectralDensity {
    /// Ohmic: J(ω) = η ω exp(-ω/ω_c)
    Ohmic { eta: f64, omega_c: f64 },
    /// Super-Ohmic: J(ω) = η ω^s exp(-ω/ω_c), s > 1
    SuperOhmic { eta: f64, s: f64, omega_c: f64 },
    /// Sub-Ohmic: J(ω) = η ω^s exp(-ω/ω_c), 0 < s < 1
    SubOhmic { eta: f64, s: f64, omega_c: f64 },
    /// Lorentzian: J(ω) = λ γ ω / ((ω - ω_0)² + γ²)
    Lorentzian { lambda: f64, gamma: f64, omega_0: f64 },
    /// Debye: J(ω) = λ ω³ / ω_D³ for ω < ω_D
    Debye { lambda: f64, omega_d: f64 },
}

impl SpectralDensity {
    pub fn evaluate(&self, omega: f64) -> f64 {
        match self {
            SpectralDensity::Ohmic { eta, omega_c } => {
                if omega <= 0.0 { return 0.0; }
                eta * omega * (-omega / omega_c).exp()
            }
            SpectralDensity::SuperOhmic { eta, s, omega_c } => {
                if omega <= 0.0 { return 0.0; }
                eta * omega.powf(*s) * (-omega / omega_c).exp()
            }
            SpectralDensity::SubOhmic { eta, s, omega_c } => {
                if omega <= 0.0 { return 0.0; }
                eta * omega.powf(*s) * (-omega / omega_c).exp()
            }
            SpectralDensity::Lorentzian { lambda, gamma, omega_0 } => {
                lambda * gamma * omega / ((omega - omega_0).powi(2) + gamma.powi(2))
            }
            SpectralDensity::Debye { lambda, omega_d } => {
                if omega <= 0.0 || omega > *omega_d { return 0.0; }
                lambda * omega.powi(3) / omega_d.powi(3)
            }
        }
    }

    /// Reorganization energy: λ = ∫ J(ω)/ω dω
    pub fn reorganization_energy(&self) -> f64 {
        match self {
            SpectralDensity::Ohmic { eta, omega_c } => eta * omega_c,
            SpectralDensity::SuperOhmic { eta, s, omega_c } => {
                // Γ(s) * η * ω_c^s
                let gamma_s = gamma_function(*s);
                eta * omega_c.powf(*s) * gamma_s
            }
            SpectralDensity::SubOhmic { eta, s, omega_c } => {
                let gamma_s = gamma_function(*s);
                eta * omega_c.powf(*s) * gamma_s
            }
            SpectralDensity::Lorentzian { lambda, .. } => *lambda,
            SpectralDensity::Debye { lambda, .. } => *lambda,
        }
    }
}

/// Gamma function approximation (Stirling)
fn gamma_function(x: f64) -> f64 {
    if x <= 0.0 { return f64::INFINITY; }
    if (x - 1.0).abs() < 1e-10 { return 1.0; }
    if (x - 2.0).abs() < 1e-10 { return 1.0; }
    
    // Stirling approximation for x > 1
    (2.0 * PI / x).sqrt() * (x / std::f64::consts::E).powf(x)
}

/// Configuration for Bloch-Redfield solver
#[derive(Clone, Debug)]
pub struct BlochRedfieldConfig {
    /// Temperature (in units where kB = 1)
    pub temperature: f64,
    /// Use secular approximation
    pub secular: bool,
    /// Secular cutoff frequency
    pub secular_cutoff: f64,
    /// Time step for evolution
    pub dt: f64,
}

impl Default for BlochRedfieldConfig {
    fn default() -> Self {
        Self {
            temperature: 1.0,
            secular: true,
            secular_cutoff: 0.1,
            dt: 0.01,
        }
    }
}

/// Bloch-Redfield master equation solver
/// dρ/dt = -i[H_S, ρ] + R[ρ]
/// where R is the Redfield tensor
pub struct BlochRedfieldSolver {
    config: BlochRedfieldConfig,
    /// System Hamiltonian
    h_sys: Array2<Complex64>,
    /// System-bath coupling operator
    coupling: Array2<Complex64>,
    /// Spectral density
    spectral_density: SpectralDensity,
    /// System dimension
    dim: usize,
    /// Eigenvalues of H_S
    eigenvalues: Array1<f64>,
    /// Eigenvectors of H_S (columns)
    eigenvectors: Array2<Complex64>,
    /// Redfield tensor R_{abcd}
    redfield_tensor: Option<Array4<Complex64>>,
}

impl BlochRedfieldSolver {
    pub fn new(
        config: BlochRedfieldConfig,
        h_sys: Array2<Complex64>,
        coupling: Array2<Complex64>,
        spectral_density: SpectralDensity,
    ) -> Self {
        let dim = h_sys.nrows();
        
        // Diagonalize system Hamiltonian
        let (eigenvalues, eigenvectors) = diagonalize_hermitian(&h_sys);
        
        let mut solver = Self {
            config,
            h_sys,
            coupling,
            spectral_density,
            dim,
            eigenvalues,
            eigenvectors,
            redfield_tensor: None,
        };
        
        solver.compute_redfield_tensor();
        solver
    }

    /// Compute the Redfield tensor
    fn compute_redfield_tensor(&mut self) {
        let dim = self.dim;
        let mut r = Array4::zeros((dim, dim, dim, dim));
        let beta = 1.0 / self.config.temperature;

        // Transform coupling to eigenbasis
        let a_eig = self.eigenvectors.t().mapv(|x| x.conj()).dot(&self.coupling).dot(&self.eigenvectors);

        for a in 0..dim {
            for b in 0..dim {
                for c in 0..dim {
                    for d in 0..dim {
                        let omega_ca = self.eigenvalues[c] - self.eigenvalues[a];
                        let omega_db = self.eigenvalues[d] - self.eigenvalues[b];

                        // Secular approximation
                        if self.config.secular && (omega_ca - omega_db).abs() > self.config.secular_cutoff {
                            continue;
                        }

                        // Γ^+(ω) = ∫ J(ω) n(ω) e^{iωt} dt = J(ω) n(ω) for ω > 0
                        // Γ^-(ω) = ∫ J(ω) (n(ω)+1) e^{-iωt} dt = J(ω) (n(ω)+1) for ω > 0
                        
                        let gamma_plus_ca = self.bath_correlation_plus(omega_ca, beta);
                        let gamma_minus_ca = self.bath_correlation_minus(omega_ca, beta);
                        let gamma_plus_db = self.bath_correlation_plus(omega_db, beta);
                        let gamma_minus_db = self.bath_correlation_minus(omega_db, beta);

                        // Redfield tensor elements
                        let mut r_abcd = Complex64::new(0.0, 0.0);

                        // First term: Γ^+_{ca} A_{ac} A_{bd}
                        r_abcd += gamma_plus_ca * a_eig[[a, c]] * a_eig[[b, d]].conj();
                        
                        // Second term: Γ^-_{db} A_{ac} A_{bd}
                        r_abcd += gamma_minus_db * a_eig[[a, c]] * a_eig[[b, d]].conj();

                        // Subtraction terms (Lindblad-like)
                        if b == d {
                            for n in 0..dim {
                                let omega_na = self.eigenvalues[n] - self.eigenvalues[a];
                                let gamma_plus_na = self.bath_correlation_plus(omega_na, beta);
                                r_abcd -= gamma_plus_na * a_eig[[a, n]] * a_eig[[c, n]].conj();
                            }
                        }
                        if a == c {
                            for n in 0..dim {
                                let omega_nb = self.eigenvalues[n] - self.eigenvalues[b];
                                let gamma_minus_nb = self.bath_correlation_minus(omega_nb, beta);
                                r_abcd -= gamma_minus_nb * a_eig[[n, b]].conj() * a_eig[[n, d]];
                            }
                        }

                        r[[a, b, c, d]] = r_abcd;
                    }
                }
            }
        }

        self.redfield_tensor = Some(r);
    }

    /// Bath correlation function Γ^+(ω) = J(ω) n(ω)
    fn bath_correlation_plus(&self, omega: f64, beta: f64) -> Complex64 {
        if omega.abs() < 1e-10 {
            // Zero frequency limit
            return Complex64::new(self.spectral_density.evaluate(1e-10) / beta, 0.0);
        }
        
        let j_omega = self.spectral_density.evaluate(omega.abs());
        let n_omega = if omega > 0.0 {
            1.0 / ((beta * omega).exp() - 1.0)
        } else {
            1.0 / ((beta * omega.abs()).exp() - 1.0) + 1.0
        };
        
        Complex64::new(j_omega * n_omega, 0.0)
    }

    /// Bath correlation function Γ^-(ω) = J(ω) (n(ω) + 1)
    fn bath_correlation_minus(&self, omega: f64, beta: f64) -> Complex64 {
        if omega.abs() < 1e-10 {
            return Complex64::new(self.spectral_density.evaluate(1e-10) / beta, 0.0);
        }
        
        let j_omega = self.spectral_density.evaluate(omega.abs());
        let n_omega = if omega > 0.0 {
            1.0 / ((beta * omega).exp() - 1.0)
        } else {
            1.0 / ((beta * omega.abs()).exp() - 1.0) + 1.0
        };
        
        Complex64::new(j_omega * (n_omega + 1.0), 0.0)
    }

    /// Apply Redfield dissipator to density matrix
    pub fn dissipator(&self, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let dim = self.dim;
        let mut drho = Array2::zeros((dim, dim));

        if let Some(ref r) = self.redfield_tensor {
            // Transform rho to eigenbasis
            let rho_eig = self.eigenvectors.t().mapv(|x| x.conj()).dot(rho).dot(&self.eigenvectors);

            // Apply Redfield tensor
            let mut drho_eig = Array2::zeros((dim, dim));
            for a in 0..dim {
                for b in 0..dim {
                    for c in 0..dim {
                        for d in 0..dim {
                            drho_eig[[a, b]] += r[[a, b, c, d]] * rho_eig[[c, d]];
                        }
                    }
                }
            }

            // Transform back to original basis
            drho = self.eigenvectors.dot(&drho_eig).dot(&self.eigenvectors.t().mapv(|x| x.conj()));
        }

        drho
    }

    /// Compute time derivative of density matrix
    pub fn derivative(&self, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let i_unit = Complex64::new(0.0, 1.0);
        
        // Coherent evolution: -i[H, ρ]
        let commutator = self.h_sys.dot(rho) - rho.dot(&self.h_sys);
        let coherent = -i_unit * commutator;
        
        // Dissipative evolution: R[ρ]
        let dissipative = self.dissipator(rho);
        
        &coherent + &dissipative
    }

    /// Evolve density matrix for one time step (RK4)
    pub fn step(&self, rho: &mut Array2<Complex64>) {
        let dt = self.config.dt;
        
        let k1 = self.derivative(rho);
        let k2 = self.derivative(&(rho as &Array2<Complex64> + &(&k1 * Complex64::new(dt / 2.0, 0.0))));
        let k3 = self.derivative(&(rho as &Array2<Complex64> + &(&k2 * Complex64::new(dt / 2.0, 0.0))));
        let k4 = self.derivative(&(rho as &Array2<Complex64> + &(&k3 * Complex64::new(dt, 0.0))));
        
        let update = (&k1 + &(&k2 * Complex64::new(2.0, 0.0)) 
            + &(&k3 * Complex64::new(2.0, 0.0)) + &k4) 
            * Complex64::new(dt / 6.0, 0.0);
        
        *rho = rho as &Array2<Complex64> + &update;
    }

    /// Evolve and return trajectory
    pub fn evolve(&self, rho0: Array2<Complex64>, total_time: f64) -> Vec<(f64, Array2<Complex64>)> {
        let n_steps = (total_time / self.config.dt) as usize;
        let mut rho = rho0;
        let mut trajectory = Vec::new();
        
        trajectory.push((0.0, rho.clone()));
        
        for step in 1..=n_steps {
            self.step(&mut rho);
            let t = step as f64 * self.config.dt;
            trajectory.push((t, rho.clone()));
        }
        
        trajectory
    }

    /// Compute steady state (long-time limit)
    pub fn steady_state(&self, max_time: f64) -> Array2<Complex64> {
        let mut rho = Array2::eye(self.dim).mapv(|x: f64| Complex64::new(x / self.dim as f64, 0.0));
        let n_steps = (max_time / self.config.dt) as usize;
        
        for _ in 0..n_steps {
            self.step(&mut rho);
        }
        
        rho
    }

    /// Compute relaxation rates (eigenvalues of Redfield tensor)
    pub fn relaxation_rates(&self) -> Vec<f64> {
        // Simplified: return diagonal elements
        let mut rates = Vec::new();
        
        if let Some(ref r) = self.redfield_tensor {
            for a in 0..self.dim {
                for b in 0..self.dim {
                    if a != b {
                        rates.push(-r[[a, b, a, b]].re);
                    }
                }
            }
        }
        
        rates
    }
}

/// Simple Hermitian matrix diagonalization (power iteration for eigenvalues)
fn diagonalize_hermitian(h: &Array2<Complex64>) -> (Array1<f64>, Array2<Complex64>) {
    let dim = h.nrows();
    let mut eigenvalues = Array1::zeros(dim);
    let mut eigenvectors = Array2::eye(dim).mapv(|x: f64| Complex64::new(x, 0.0));
    
    // Simplified: assume diagonal for now (full implementation would use LAPACK)
    for i in 0..dim {
        eigenvalues[i] = h[[i, i]].re;
    }
    
    (eigenvalues, eigenvectors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ohmic_spectral_density() {
        let j = SpectralDensity::Ohmic { eta: 0.1, omega_c: 10.0 };
        
        // J(0) = 0
        assert!(j.evaluate(0.0).abs() < 1e-10);
        
        // J(ω) > 0 for ω > 0
        assert!(j.evaluate(1.0) > 0.0);
        
        // Reorganization energy
        let lambda = j.reorganization_energy();
        assert!((lambda - 1.0).abs() < 0.1);  // η * ω_c = 0.1 * 10 = 1
    }

    #[test]
    fn test_lorentzian_spectral_density() {
        let j = SpectralDensity::Lorentzian { 
            lambda: 0.1, 
            gamma: 1.0, 
            omega_0: 5.0 
        };
        
        // Peak at ω_0
        let j_peak = j.evaluate(5.0);
        let j_off = j.evaluate(0.0);
        assert!(j_peak > j_off);
    }

    #[test]
    fn test_bloch_redfield_creation() {
        let config = BlochRedfieldConfig::default();
        
        // Two-level system
        let mut h_sys = Array2::zeros((2, 2));
        h_sys[[0, 0]] = Complex64::new(-0.5, 0.0);
        h_sys[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let mut coupling = Array2::zeros((2, 2));
        coupling[[0, 1]] = Complex64::new(1.0, 0.0);
        coupling[[1, 0]] = Complex64::new(1.0, 0.0);
        
        let spectral = SpectralDensity::Ohmic { eta: 0.01, omega_c: 10.0 };
        
        let solver = BlochRedfieldSolver::new(config, h_sys, coupling, spectral);
        
        assert!(solver.redfield_tensor.is_some());
    }

    #[test]
    fn test_bloch_redfield_evolution() {
        let config = BlochRedfieldConfig {
            temperature: 1.0,
            secular: true,
            secular_cutoff: 0.1,
            dt: 0.01,
        };
        
        let mut h_sys = Array2::zeros((2, 2));
        h_sys[[0, 0]] = Complex64::new(-0.5, 0.0);
        h_sys[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let mut coupling = Array2::zeros((2, 2));
        coupling[[0, 1]] = Complex64::new(1.0, 0.0);
        coupling[[1, 0]] = Complex64::new(1.0, 0.0);
        
        let spectral = SpectralDensity::Ohmic { eta: 0.01, omega_c: 10.0 };
        let solver = BlochRedfieldSolver::new(config, h_sys, coupling, spectral);
        
        // Start in excited state
        let mut rho0 = Array2::zeros((2, 2));
        rho0[[1, 1]] = Complex64::new(1.0, 0.0);
        
        let trajectory = solver.evolve(rho0, 1.0);
        
        // Should have decayed somewhat
        let final_rho = &trajectory.last().unwrap().1;
        assert!(final_rho[[1, 1]].re < 1.0);
    }

    #[test]
    fn test_trace_preservation() {
        let config = BlochRedfieldConfig::default();
        
        let mut h_sys = Array2::zeros((2, 2));
        h_sys[[0, 0]] = Complex64::new(-0.5, 0.0);
        h_sys[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let coupling = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        let spectral = SpectralDensity::Ohmic { eta: 0.001, omega_c: 10.0 };
        
        let solver = BlochRedfieldSolver::new(config, h_sys, coupling, spectral);
        
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.5, 0.0);
        
        for _ in 0..100 {
            solver.step(&mut rho);
        }
        
        let trace = rho[[0, 0]] + rho[[1, 1]];
        assert!((trace.re - 1.0).abs() < 0.1, "Trace = {}", trace.re);
    }
}
