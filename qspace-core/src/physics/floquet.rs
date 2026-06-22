//! Floquet Theory for Periodically Driven Quantum Systems
//!
//! Implements Floquet formalism for systems with time-periodic Hamiltonians:
//! H(t) = H(t + T) where T is the driving period.

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Floquet mode representation
#[derive(Clone, Debug)]
pub struct FloquetMode {
    /// Quasi-energy (defined modulo ℏω)
    pub quasi_energy: f64,
    /// Floquet state at t=0
    pub state: Array1<Complex64>,
    /// Fourier components of the Floquet mode
    pub fourier_components: Vec<Array1<Complex64>>,
}

/// Configuration for Floquet analysis
#[derive(Clone, Debug)]
pub struct FloquetConfig {
    /// Driving period T
    pub period: f64,
    /// Number of Fourier components to keep
    pub n_fourier: usize,
    /// Number of time steps per period for propagator
    pub n_steps: usize,
    /// Convergence tolerance
    pub tolerance: f64,
}

impl Default for FloquetConfig {
    fn default() -> Self {
        Self {
            period: 1.0,
            n_fourier: 10,
            n_steps: 100,
            tolerance: 1e-10,
        }
    }
}

/// Floquet solver for periodically driven systems
pub struct FloquetSolver {
    config: FloquetConfig,
    /// Hilbert space dimension
    dim: usize,
}

impl FloquetSolver {
    pub fn new(dim: usize, config: FloquetConfig) -> Self {
        Self { config, dim }
    }

    /// Compute the one-period propagator U(T, 0)
    /// by time-ordered integration of the Schrödinger equation
    pub fn compute_propagator<F>(&self, hamiltonian: F) -> Array2<Complex64>
    where
        F: Fn(f64) -> Array2<Complex64>,
    {
        let dt = self.config.period / self.config.n_steps as f64;
        let mut u = Array2::eye(self.dim).mapv(|x| Complex64::new(x, 0.0));

        for i in 0..self.config.n_steps {
            let t = i as f64 * dt;
            let h = hamiltonian(t);
            
            // Simple first-order: U(t+dt) ≈ exp(-i H dt) U(t)
            // For better accuracy, use midpoint or RK4
            let exp_h = self.matrix_exp_approx(&h, -dt);
            u = exp_h.dot(&u);
        }

        u
    }

    /// Approximate matrix exponential exp(α * H) using Taylor series
    fn matrix_exp_approx(&self, h: &Array2<Complex64>, alpha: f64) -> Array2<Complex64> {
        let scale = Complex64::new(0.0, alpha);
        let scaled_h = h.mapv(|x| x * scale);
        
        let mut result = Array2::eye(self.dim).mapv(|x| Complex64::new(x, 0.0));
        let mut term = result.clone();
        
        for k in 1..20 {
            term = term.dot(&scaled_h) / Complex64::new(k as f64, 0.0);
            result = &result + &term;
            
            let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            if norm < self.config.tolerance {
                break;
            }
        }
        
        result
    }

    /// Diagonalize the propagator to get Floquet modes
    pub fn compute_floquet_modes<F>(&self, hamiltonian: F) -> Vec<FloquetMode>
    where
        F: Fn(f64) -> Array2<Complex64>,
    {
        let u = self.compute_propagator(&hamiltonian);
        
        // Eigenvalues of U are e^{-i ε_n T / ℏ}
        // Quasi-energies: ε_n = -ℏ arg(λ_n) / T
        let (eigenvalues, eigenvectors) = self.diagonalize_unitary(&u);
        
        let omega = 2.0 * PI / self.config.period;
        
        eigenvalues.iter().zip(eigenvectors.iter()).map(|(&lambda, state)| {
            let quasi_energy = -lambda.arg() / self.config.period;
            
            // Compute Fourier components of the Floquet mode
            let fourier_components = self.compute_fourier_components(
                state, &hamiltonian, quasi_energy
            );
            
            FloquetMode {
                quasi_energy,
                state: state.clone(),
                fourier_components,
            }
        }).collect()
    }

    /// Diagonalize a unitary matrix (simplified)
    fn diagonalize_unitary(&self, u: &Array2<Complex64>) -> (Vec<Complex64>, Vec<Array1<Complex64>>) {
        // For small matrices, use power iteration or direct methods
        // This is a simplified version
        let n = u.nrows();
        let mut eigenvalues = Vec::new();
        let mut eigenvectors = Vec::new();
        
        // Start with random vectors and iterate
        for i in 0..n {
            let mut v = Array1::zeros(n);
            v[i] = Complex64::new(1.0, 0.0);
            
            // Power iteration
            for _ in 0..100 {
                let new_v = u.dot(&v);
                let norm: f64 = new_v.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
                v = new_v.mapv(|x| x / Complex64::new(norm, 0.0));
            }
            
            // Rayleigh quotient for eigenvalue
            let uv = u.dot(&v);
            let lambda: Complex64 = v.iter().zip(uv.iter())
                .map(|(vi, uvi)| vi.conj() * uvi)
                .sum();
            
            eigenvalues.push(lambda);
            eigenvectors.push(v);
        }
        
        (eigenvalues, eigenvectors)
    }

    /// Compute Fourier components of a Floquet mode
    fn compute_fourier_components<F>(
        &self,
        state: &Array1<Complex64>,
        hamiltonian: &F,
        quasi_energy: f64,
    ) -> Vec<Array1<Complex64>>
    where
        F: Fn(f64) -> Array2<Complex64>,
    {
        let n_fourier = self.config.n_fourier;
        let dt = self.config.period / self.config.n_steps as f64;
        let omega = 2.0 * PI / self.config.period;
        
        let mut components = vec![Array1::zeros(self.dim); 2 * n_fourier + 1];
        
        // Time-evolve the state and extract Fourier components
        let mut psi = state.clone();
        
        for i in 0..self.config.n_steps {
            let t = i as f64 * dt;
            
            // Add contribution to each Fourier component
            for m in -(n_fourier as i32)..=(n_fourier as i32) {
                let idx = (m + n_fourier as i32) as usize;
                let phase = Complex64::new(0.0, (m as f64 * omega - quasi_energy) * t).exp();
                
                for j in 0..self.dim {
                    components[idx][j] += psi[j] * phase * Complex64::new(dt / self.config.period, 0.0);
                }
            }
            
            // Evolve state
            let h = hamiltonian(t);
            let exp_h = self.matrix_exp_approx(&h, -dt);
            psi = exp_h.dot(&psi);
        }
        
        components
    }

    /// Compute the effective (Floquet) Hamiltonian
    /// H_F = (i/T) ln(U(T,0))
    pub fn effective_hamiltonian<F>(&self, hamiltonian: F) -> Array2<Complex64>
    where
        F: Fn(f64) -> Array2<Complex64>,
    {
        let u = self.compute_propagator(&hamiltonian);
        
        // H_F = (i/T) ln(U)
        // For unitary U with eigenvalues e^{iθ}, ln(U) has eigenvalues iθ
        let (eigenvalues, eigenvectors) = self.diagonalize_unitary(&u);
        
        let mut h_eff = Array2::zeros((self.dim, self.dim));
        
        for (lambda, v) in eigenvalues.iter().zip(eigenvectors.iter()) {
            let theta = lambda.arg();
            let energy = theta / self.config.period;
            
            // H_F = Σ ε_n |n⟩⟨n|
            for i in 0..self.dim {
                for j in 0..self.dim {
                    h_eff[[i, j]] += v[i] * v[j].conj() * Complex64::new(energy, 0.0);
                }
            }
        }
        
        h_eff
    }

    /// Compute time-averaged observables in Floquet basis
    pub fn time_averaged_expectation<F>(
        &self,
        observable: &Array2<Complex64>,
        floquet_modes: &[FloquetMode],
        initial_state: &Array1<Complex64>,
    ) -> f64 {
        // Decompose initial state in Floquet basis
        let mut result = 0.0;
        
        for mode in floquet_modes {
            // Overlap with initial state
            let overlap: Complex64 = initial_state.iter()
                .zip(mode.state.iter())
                .map(|(a, b)| a.conj() * b)
                .sum();
            
            let prob = overlap.norm_sqr();
            
            // Expectation value in this Floquet state
            let obs_v = observable.dot(&mode.state);
            let exp_val: Complex64 = mode.state.iter()
                .zip(obs_v.iter())
                .map(|(a, b)| a.conj() * b)
                .sum();
            
            result += prob * exp_val.re;
        }
        
        result
    }
}

/// Floquet-Magnus expansion for high-frequency driving
pub struct FloquetMagnus {
    /// Driving frequency
    pub omega: f64,
    /// Order of expansion
    pub order: usize,
}

impl FloquetMagnus {
    pub fn new(omega: f64, order: usize) -> Self {
        Self { omega, order }
    }

    /// Compute effective Hamiltonian using Magnus expansion
    /// H_eff = H_0 + (1/ω)[H_1, H_{-1}] + O(1/ω²)
    pub fn effective_hamiltonian(
        &self,
        h_static: &Array2<Complex64>,
        h_drive_plus: &Array2<Complex64>,  // H_1 (coefficient of e^{iωt})
        h_drive_minus: &Array2<Complex64>, // H_{-1} (coefficient of e^{-iωt})
    ) -> Array2<Complex64> {
        let n = h_static.nrows();
        let mut h_eff = h_static.clone();
        
        if self.order >= 1 {
            // First-order correction: [H_1, H_{-1}] / ω
            let commutator = self.commutator(h_drive_plus, h_drive_minus);
            h_eff = &h_eff + &commutator.mapv(|x| x / Complex64::new(self.omega, 0.0));
        }
        
        if self.order >= 2 {
            // Second-order corrections (more complex)
            // [[H_1, H_0], H_{-1}] / ω² + [[H_{-1}, H_0], H_1] / ω²
            let comm1 = self.commutator(h_drive_plus, h_static);
            let comm2 = self.commutator(&comm1, h_drive_minus);
            
            let comm3 = self.commutator(h_drive_minus, h_static);
            let comm4 = self.commutator(&comm3, h_drive_plus);
            
            let correction = (&comm2 + &comm4).mapv(|x| x / Complex64::new(self.omega * self.omega, 0.0));
            h_eff = &h_eff + &correction;
        }
        
        h_eff
    }

    fn commutator(&self, a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
        let ab = a.dot(b);
        let ba = b.dot(a);
        &ab - &ba
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_floquet_static_hamiltonian() {
        // For static H, Floquet modes are just eigenstates
        let dim = 2;
        let config = FloquetConfig {
            period: 1.0,
            n_fourier: 5,
            n_steps: 100,
            tolerance: 1e-10,
        };
        
        let solver = FloquetSolver::new(dim, config);
        
        // Static Pauli Z Hamiltonian
        let h_static = |_t: f64| {
            let mut h = Array2::zeros((2, 2));
            h[[0, 0]] = Complex64::new(1.0, 0.0);
            h[[1, 1]] = Complex64::new(-1.0, 0.0);
            h
        };
        
        let modes = solver.compute_floquet_modes(h_static);
        
        assert_eq!(modes.len(), 2);
        // Quasi-energies should be ±1 (modulo 2π/T)
    }

    #[test]
    fn test_floquet_propagator_unitary() {
        let dim = 2;
        let config = FloquetConfig::default();
        let solver = FloquetSolver::new(dim, config);
        
        let h = |_t: f64| {
            let mut h = Array2::zeros((2, 2));
            h[[0, 1]] = Complex64::new(0.5, 0.0);
            h[[1, 0]] = Complex64::new(0.5, 0.0);
            h
        };
        
        let u = solver.compute_propagator(h);
        
        // Check unitarity: U†U ≈ I
        let u_dag = u.t().mapv(|x| x.conj());
        let product = u_dag.dot(&u);
        
        for i in 0..dim {
            for j in 0..dim {
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((product[[i, j]].re - expected).abs() < 0.1,
                    "U†U[{},{}] = {}", i, j, product[[i, j]]);
            }
        }
    }

    #[test]
    fn test_floquet_magnus_static() {
        // For static Hamiltonian, Magnus should return the same
        let magnus = FloquetMagnus::new(10.0, 2);
        
        let mut h_static = Array2::zeros((2, 2));
        h_static[[0, 0]] = Complex64::new(1.0, 0.0);
        h_static[[1, 1]] = Complex64::new(-1.0, 0.0);
        
        let h_drive = Array2::zeros((2, 2));
        
        let h_eff = magnus.effective_hamiltonian(&h_static, &h_drive, &h_drive);
        
        // Should be approximately equal to h_static
        for i in 0..2 {
            for j in 0..2 {
                assert!((h_eff[[i, j]] - h_static[[i, j]]).norm() < 1e-10);
            }
        }
    }

    #[test]
    fn test_floquet_magnus_commutator() {
        let magnus = FloquetMagnus::new(1.0, 1);
        
        // [σx, σy] = 2i σz
        let mut sx = Array2::zeros((2, 2));
        sx[[0, 1]] = Complex64::new(1.0, 0.0);
        sx[[1, 0]] = Complex64::new(1.0, 0.0);
        
        let mut sy = Array2::zeros((2, 2));
        sy[[0, 1]] = Complex64::new(0.0, -1.0);
        sy[[1, 0]] = Complex64::new(0.0, 1.0);
        
        let comm = magnus.commutator(&sx, &sy);
        
        // Should be 2i * σz
        assert!((comm[[0, 0]].im - 2.0).abs() < 1e-10);
        assert!((comm[[1, 1]].im + 2.0).abs() < 1e-10);
    }
}
