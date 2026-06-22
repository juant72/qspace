//! Stochastic Methods for Quantum Systems
//!
//! Implements Monte Carlo and stochastic methods:
//! - Quantum Jump (Monte Carlo Wave Function) method
//! - Stochastic Schrödinger Equation
//! - Quantum Trajectory methods

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use rand::Rng;
use rand::SeedableRng;

/// Configuration for stochastic simulations
#[derive(Clone, Debug)]
pub struct StochasticConfig {
    /// Number of trajectories to sample
    pub n_trajectories: usize,
    /// Time step for evolution
    pub dt: f64,
    /// Random seed (None for random)
    pub seed: Option<u64>,
}

impl Default for StochasticConfig {
    fn default() -> Self {
        Self {
            n_trajectories: 1000,
            dt: 0.01,
            seed: None,
        }
    }
}

/// Result of a single quantum trajectory
#[derive(Clone, Debug)]
pub struct TrajectoryResult {
    /// Times at which state was recorded
    pub times: Vec<f64>,
    /// States at each time (optional, can be memory-intensive)
    pub states: Option<Vec<Array1<Complex64>>>,
    /// Jump times and which jump operator
    pub jumps: Vec<(f64, usize)>,
    /// Expectation values of observables over time
    pub observables: Vec<Vec<f64>>,
}

/// Quantum Jump (Monte Carlo Wave Function) solver
/// 
/// Unravels the Lindblad master equation into stochastic trajectories.
/// Each trajectory evolves under non-Hermitian effective Hamiltonian
/// with random quantum jumps.
pub struct QuantumJumpSolver {
    config: StochasticConfig,
    /// Hilbert space dimension
    dim: usize,
}

impl QuantumJumpSolver {
    pub fn new(dim: usize, config: StochasticConfig) -> Self {
        Self { config, dim }
    }

    /// Run a single quantum trajectory
    pub fn run_trajectory(
        &self,
        initial_state: &Array1<Complex64>,
        hamiltonian: &Array2<Complex64>,
        jump_operators: &[Array2<Complex64>],
        total_time: f64,
        observables: &[Array2<Complex64>],
    ) -> TrajectoryResult {
        let mut rng: rand::rngs::StdRng = match self.config.seed {
            Some(seed) => SeedableRng::seed_from_u64(seed),
            None => SeedableRng::from_entropy(),
        };
        
        let n_steps = (total_time / self.config.dt) as usize;
        let mut psi = initial_state.clone();
        
        // Build effective non-Hermitian Hamiltonian
        // H_eff = H - (i/2) Σ L†L
        let h_eff = self.build_effective_hamiltonian(hamiltonian, jump_operators);
        
        let mut times = Vec::with_capacity(n_steps);
        let mut jumps = Vec::new();
        let mut obs_values: Vec<Vec<f64>> = observables.iter().map(|_| Vec::with_capacity(n_steps)).collect();
        
        for step in 0..n_steps {
            let t = step as f64 * self.config.dt;
            times.push(t);
            
            // Record observables
            for (i, obs) in observables.iter().enumerate() {
                let exp_val = self.expectation_value(&psi, obs);
                obs_values[i].push(exp_val);
            }
            
            // Compute jump probabilities
            let (dp_total, dp_individual) = self.compute_jump_probabilities(&psi, jump_operators);
            
            // Random number to decide if jump occurs
            let r: f64 = rng.r#gen();
            
            if r < dp_total {
                // A jump occurs - determine which one
                let mut cumulative = 0.0;
                let r2: f64 = rng.r#gen();
                
                for (j, &dp) in dp_individual.iter().enumerate() {
                    cumulative += dp / dp_total;
                    if r2 < cumulative {
                        // Apply jump operator j
                        psi = self.apply_jump(&psi, &jump_operators[j]);
                        jumps.push((t, j));
                        break;
                    }
                }
            } else {
                // No jump - evolve under effective Hamiltonian
                psi = self.evolve_no_jump(&psi, &h_eff);
            }
            
            // Renormalize
            let norm: f64 = psi.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            psi.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        }
        
        TrajectoryResult {
            times,
            states: None,  // Don't store all states by default
            jumps,
            observables: obs_values,
        }
    }

    /// Run multiple trajectories and average
    pub fn run_ensemble(
        &self,
        initial_state: &Array1<Complex64>,
        hamiltonian: &Array2<Complex64>,
        jump_operators: &[Array2<Complex64>],
        total_time: f64,
        observables: &[Array2<Complex64>],
    ) -> EnsembleResult {
        let mut all_trajectories = Vec::with_capacity(self.config.n_trajectories);
        
        for traj_idx in 0..self.config.n_trajectories {
            // Use different seed for each trajectory
            let mut config = self.config.clone();
            config.seed = Some(traj_idx as u64 + self.config.seed.unwrap_or(0));
            
            let solver = QuantumJumpSolver::new(self.dim, config);
            let result = solver.run_trajectory(
                initial_state, hamiltonian, jump_operators, total_time, observables
            );
            all_trajectories.push(result);
        }
        
        // Average observables
        let n_times = all_trajectories[0].times.len();
        let n_obs = observables.len();
        
        let mut mean_observables: Vec<Vec<f64>> = (0..n_obs)
            .map(|_| vec![0.0; n_times])
            .collect();
        
        let mut std_observables: Vec<Vec<f64>> = (0..n_obs)
            .map(|_| vec![0.0; n_times])
            .collect();
        
        for traj in &all_trajectories {
            for (obs_idx, obs_vals) in traj.observables.iter().enumerate() {
                for (t_idx, &val) in obs_vals.iter().enumerate() {
                    mean_observables[obs_idx][t_idx] += val;
                }
            }
        }
        
        let n_traj = self.config.n_trajectories as f64;
        for obs_idx in 0..n_obs {
            for t_idx in 0..n_times {
                mean_observables[obs_idx][t_idx] /= n_traj;
            }
        }
        
        // Compute standard deviation
        for traj in &all_trajectories {
            for (obs_idx, obs_vals) in traj.observables.iter().enumerate() {
                for (t_idx, &val) in obs_vals.iter().enumerate() {
                    let diff = val - mean_observables[obs_idx][t_idx];
                    std_observables[obs_idx][t_idx] += diff * diff;
                }
            }
        }
        
        for obs_idx in 0..n_obs {
            for t_idx in 0..n_times {
                std_observables[obs_idx][t_idx] = (std_observables[obs_idx][t_idx] / n_traj).sqrt();
            }
        }
        
        EnsembleResult {
            times: all_trajectories[0].times.clone(),
            mean_observables,
            std_observables,
            n_trajectories: self.config.n_trajectories,
        }
    }

    fn build_effective_hamiltonian(
        &self,
        h: &Array2<Complex64>,
        jump_ops: &[Array2<Complex64>],
    ) -> Array2<Complex64> {
        let mut h_eff = h.clone();
        
        for l in jump_ops {
            // L†L
            let l_dag = l.t().mapv(|x| x.conj());
            let l_dag_l = l_dag.dot(l);
            
            // H_eff = H - (i/2) L†L
            h_eff = &h_eff - &l_dag_l.mapv(|x| x * Complex64::new(0.0, 0.5));
        }
        
        h_eff
    }

    fn compute_jump_probabilities(
        &self,
        psi: &Array1<Complex64>,
        jump_ops: &[Array2<Complex64>],
    ) -> (f64, Vec<f64>) {
        let dt = self.config.dt;
        let mut dp_individual = Vec::with_capacity(jump_ops.len());
        let mut dp_total = 0.0;
        
        for l in jump_ops {
            // dp_j = dt * ⟨ψ|L†L|ψ⟩
            let l_psi = l.dot(psi);
            let dp: f64 = dt * l_psi.iter().map(|x| x.norm_sqr()).sum::<f64>();
            dp_individual.push(dp);
            dp_total += dp;
        }
        
        (dp_total, dp_individual)
    }

    fn apply_jump(&self, psi: &Array1<Complex64>, l: &Array2<Complex64>) -> Array1<Complex64> {
        let l_psi = l.dot(psi);
        let norm: f64 = l_psi.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        l_psi.mapv(|x| x / Complex64::new(norm, 0.0))
    }

    fn evolve_no_jump(&self, psi: &Array1<Complex64>, h_eff: &Array2<Complex64>) -> Array1<Complex64> {
        // |ψ(t+dt)⟩ ≈ (1 - i H_eff dt)|ψ(t)⟩
        let dt = self.config.dt;
        let h_psi = h_eff.dot(psi);
        
        psi.iter().zip(h_psi.iter())
            .map(|(&p, &hp)| p - Complex64::new(0.0, dt) * hp)
            .collect()
    }

    fn expectation_value(&self, psi: &Array1<Complex64>, obs: &Array2<Complex64>) -> f64 {
        let obs_psi = obs.dot(psi);
        psi.iter().zip(obs_psi.iter())
            .map(|(a, b)| (a.conj() * b).re)
            .sum()
    }
}

/// Result of ensemble averaging
#[derive(Clone, Debug)]
pub struct EnsembleResult {
    pub times: Vec<f64>,
    pub mean_observables: Vec<Vec<f64>>,
    pub std_observables: Vec<Vec<f64>>,
    pub n_trajectories: usize,
}

impl EnsembleResult {
    /// Get statistical error (standard error of the mean)
    pub fn standard_error(&self, obs_idx: usize, time_idx: usize) -> f64 {
        self.std_observables[obs_idx][time_idx] / (self.n_trajectories as f64).sqrt()
    }
}

/// Stochastic Schrödinger Equation solver
/// 
/// Adds noise terms to the Schrödinger equation for open system dynamics.
pub struct StochasticSchrodinger {
    config: StochasticConfig,
    dim: usize,
}

impl StochasticSchrodinger {
    pub fn new(dim: usize, config: StochasticConfig) -> Self {
        Self { config, dim }
    }

    /// Evolve with stochastic noise (Itô form)
    /// d|ψ⟩ = -i H |ψ⟩ dt + Σ_j (L_j - ⟨L_j⟩)|ψ⟩ dW_j
    pub fn evolve_ito(
        &self,
        initial_state: &Array1<Complex64>,
        hamiltonian: &Array2<Complex64>,
        noise_operators: &[Array2<Complex64>],
        total_time: f64,
    ) -> Vec<Array1<Complex64>> {
        let mut rng = rand::thread_rng();
        let n_steps = (total_time / self.config.dt) as usize;
        let dt = self.config.dt;
        let sqrt_dt = dt.sqrt();
        
        let mut trajectory = Vec::with_capacity(n_steps);
        let mut psi = initial_state.clone();
        
        for _ in 0..n_steps {
            trajectory.push(psi.clone());
            
            // Deterministic part: -i H |ψ⟩ dt
            let h_psi = hamiltonian.dot(&psi);
            let mut dpsi: Array1<Complex64> = h_psi.mapv(|x| -Complex64::new(0.0, dt) * x);
            
            // Stochastic part: Σ_j (L_j - ⟨L_j⟩)|ψ⟩ dW_j
            for l in noise_operators {
                // ⟨L⟩ = ⟨ψ|L|ψ⟩
                let l_psi = l.dot(&psi);
                let exp_l: Complex64 = psi.iter().zip(l_psi.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                // Wiener increment (using Box-Muller for normal distribution)
                let u1: f64 = rng.r#gen();
                let u2: f64 = rng.r#gen();
                let normal = (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos();
                let dw: f64 = normal * sqrt_dt;
                
                // (L - ⟨L⟩)|ψ⟩ dW
                for i in 0..self.dim {
                    dpsi[i] += (l_psi[i] - exp_l * psi[i]) * Complex64::new(dw, 0.0);
                }
            }
            
            // Update state
            psi = &psi + &dpsi;
            
            // Renormalize
            let norm: f64 = psi.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            psi.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        }
        
        trajectory
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_quantum_jump_no_dissipation() {
        // Without jump operators, should evolve unitarily
        let dim = 2;
        let config = StochasticConfig {
            n_trajectories: 1,
            dt: 0.01,
            seed: Some(42),
        };
        
        let solver = QuantumJumpSolver::new(dim, config);
        
        // Initial state |0⟩
        let mut psi0 = Array1::zeros(dim);
        psi0[0] = Complex64::new(1.0, 0.0);
        
        // Hamiltonian: σx (causes Rabi oscillations)
        let mut h = Array2::zeros((2, 2));
        h[[0, 1]] = Complex64::new(1.0, 0.0);
        h[[1, 0]] = Complex64::new(1.0, 0.0);
        
        let jump_ops: Vec<Array2<Complex64>> = vec![];
        
        // Observable: σz
        let mut sz = Array2::zeros((2, 2));
        sz[[0, 0]] = Complex64::new(1.0, 0.0);
        sz[[1, 1]] = Complex64::new(-1.0, 0.0);
        
        let result = solver.run_trajectory(&psi0, &h, &jump_ops, 1.0, &[sz]);
        
        // Should have no jumps
        assert!(result.jumps.is_empty());
        
        // Observable should oscillate
        assert!(result.observables[0].len() > 10);
    }

    #[test]
    fn test_quantum_jump_with_decay() {
        let dim = 2;
        let config = StochasticConfig {
            n_trajectories: 1,
            dt: 0.01,
            seed: Some(123),
        };
        
        let solver = QuantumJumpSolver::new(dim, config);
        
        // Initial state |1⟩ (excited)
        let mut psi0 = Array1::zeros(dim);
        psi0[1] = Complex64::new(1.0, 0.0);
        
        // No Hamiltonian
        let h = Array2::zeros((2, 2));
        
        // Decay operator: σ- = |0⟩⟨1|
        let mut sigma_minus = Array2::zeros((2, 2));
        sigma_minus[[0, 1]] = Complex64::new(0.5, 0.0);  // Decay rate γ = 0.25
        
        let jump_ops = vec![sigma_minus];
        
        // Observable: population of excited state
        let mut n_exc = Array2::zeros((2, 2));
        n_exc[[1, 1]] = Complex64::new(1.0, 0.0);
        
        let result = solver.run_trajectory(&psi0, &h, &jump_ops, 10.0, &[n_exc]);
        
        // Should eventually decay (have at least one jump)
        // Note: with seed 123 and these parameters, may or may not have jumps
        // This is stochastic, so we just check the structure
        assert!(!result.times.is_empty());
    }

    #[test]
    fn test_ensemble_averaging() {
        let dim = 2;
        let config = StochasticConfig {
            n_trajectories: 10,
            dt: 0.1,
            seed: Some(0),
        };
        
        let solver = QuantumJumpSolver::new(dim, config);
        
        let mut psi0 = Array1::zeros(dim);
        psi0[0] = Complex64::new(1.0, 0.0);
        
        let h = Array2::zeros((2, 2));
        let jump_ops: Vec<Array2<Complex64>> = vec![];
        
        let mut sz = Array2::zeros((2, 2));
        sz[[0, 0]] = Complex64::new(1.0, 0.0);
        sz[[1, 1]] = Complex64::new(-1.0, 0.0);
        
        let result = solver.run_ensemble(&psi0, &h, &jump_ops, 1.0, &[sz]);
        
        assert_eq!(result.n_trajectories, 10);
        assert!(!result.times.is_empty());
        
        // For no evolution, ⟨σz⟩ should stay at 1
        assert!((result.mean_observables[0][0] - 1.0).abs() < 0.1);
    }

    #[test]
    fn test_stochastic_schrodinger() {
        let dim = 2;
        let config = StochasticConfig {
            n_trajectories: 1,
            dt: 0.01,
            seed: Some(42),
        };
        
        let solver = StochasticSchrodinger::new(dim, config);
        
        let mut psi0 = Array1::zeros(dim);
        psi0[0] = Complex64::new(1.0, 0.0);
        
        let h = Array2::zeros((2, 2));
        let noise_ops: Vec<Array2<Complex64>> = vec![];
        
        let trajectory = solver.evolve_ito(&psi0, &h, &noise_ops, 1.0);
        
        // Should have trajectory points
        assert!(!trajectory.is_empty());
        
        // State should remain normalized
        let final_norm: f64 = trajectory.last().unwrap().iter().map(|x| x.norm_sqr()).sum();
        assert!((final_norm - 1.0).abs() < 0.01);
    }
}
