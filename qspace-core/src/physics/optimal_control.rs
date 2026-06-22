//! Optimal Control Methods
//!
//! Implements GRAPE (Gradient Ascent Pulse Engineering) and Krotov
//! algorithms for quantum optimal control.

use ndarray::{Array1, Array2, Array3};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Configuration for optimal control
#[derive(Clone, Debug)]
pub struct OptimalControlConfig {
    /// Number of time steps
    pub n_steps: usize,
    /// Total evolution time
    pub total_time: f64,
    /// Maximum number of iterations
    pub max_iterations: usize,
    /// Convergence tolerance
    pub tolerance: f64,
    /// Learning rate for GRAPE
    pub learning_rate: f64,
    /// Maximum pulse amplitude
    pub max_amplitude: f64,
    /// Regularization parameter (penalizes large pulses)
    pub lambda_reg: f64,
}

impl Default for OptimalControlConfig {
    fn default() -> Self {
        Self {
            n_steps: 100,
            total_time: 10.0,
            max_iterations: 1000,
            tolerance: 1e-6,
            learning_rate: 0.01,
            max_amplitude: 1.0,
            lambda_reg: 0.001,
        }
    }
}

/// Result of optimal control optimization
#[derive(Clone, Debug)]
pub struct OptimalControlResult {
    /// Optimized control pulses (n_controls x n_steps)
    pub pulses: Array2<f64>,
    /// Final fidelity achieved
    pub fidelity: f64,
    /// Fidelity history over iterations
    pub fidelity_history: Vec<f64>,
    /// Number of iterations performed
    pub iterations: usize,
    /// Whether optimization converged
    pub converged: bool,
}

/// GRAPE (Gradient Ascent Pulse Engineering) optimizer
/// 
/// Optimizes control pulses to maximize fidelity with target unitary
pub struct GRAPEOptimizer {
    config: OptimalControlConfig,
    /// Drift Hamiltonian H_0
    h_drift: Array2<Complex64>,
    /// Control Hamiltonians H_k
    h_controls: Vec<Array2<Complex64>>,
    /// Target unitary
    target: Array2<Complex64>,
    /// System dimension
    dim: usize,
}

impl GRAPEOptimizer {
    pub fn new(
        config: OptimalControlConfig,
        h_drift: Array2<Complex64>,
        h_controls: Vec<Array2<Complex64>>,
        target: Array2<Complex64>,
    ) -> Self {
        let dim = h_drift.nrows();
        Self {
            config,
            h_drift,
            h_controls,
            target,
            dim,
        }
    }

    /// Run GRAPE optimization
    pub fn optimize(&self) -> OptimalControlResult {
        let n_controls = self.h_controls.len();
        let n_steps = self.config.n_steps;
        let dt = self.config.total_time / n_steps as f64;

        // Initialize random pulses
        let mut pulses = Array2::zeros((n_controls, n_steps));
        for i in 0..n_controls {
            for j in 0..n_steps {
                pulses[[i, j]] = 0.1 * (2.0 * rand_float() - 1.0);
            }
        }

        let mut fidelity_history = Vec::new();
        let mut best_fidelity = 0.0;
        let mut converged = false;

        for iteration in 0..self.config.max_iterations {
            // Forward propagation
            let propagators = self.compute_propagators(&pulses, dt);
            let forward = self.forward_propagation(&propagators);
            
            // Backward propagation
            let backward = self.backward_propagation(&propagators);
            
            // Compute fidelity
            let final_u = &forward[n_steps];
            let fidelity = self.compute_fidelity(final_u);
            fidelity_history.push(fidelity);

            // Check convergence
            if fidelity > 1.0 - self.config.tolerance {
                converged = true;
                break;
            }

            if fidelity > best_fidelity {
                best_fidelity = fidelity;
            }

            // Compute gradients
            let gradients = self.compute_gradients(&forward, &backward, dt);

            // Update pulses
            for k in 0..n_controls {
                for j in 0..n_steps {
                    let grad = gradients[[k, j]];
                    let reg = self.config.lambda_reg * pulses[[k, j]];
                    pulses[[k, j]] += self.config.learning_rate * (grad - reg);
                    
                    // Clip to max amplitude
                    pulses[[k, j]] = pulses[[k, j]]
                        .max(-self.config.max_amplitude)
                        .min(self.config.max_amplitude);
                }
            }
        }

        let final_fidelity = *fidelity_history.last().unwrap_or(&0.0);
        let iterations = fidelity_history.len();

        OptimalControlResult {
            pulses,
            fidelity: final_fidelity,
            fidelity_history,
            iterations,
            converged,
        }
    }

    /// Compute propagators for each time step
    fn compute_propagators(&self, pulses: &Array2<f64>, dt: f64) -> Vec<Array2<Complex64>> {
        let n_steps = self.config.n_steps;
        let mut propagators = Vec::with_capacity(n_steps);

        for j in 0..n_steps {
            let h = self.total_hamiltonian(pulses, j);
            let u = matrix_exp(&h, -Complex64::new(0.0, dt));
            propagators.push(u);
        }

        propagators
    }

    /// Total Hamiltonian at time step j
    fn total_hamiltonian(&self, pulses: &Array2<f64>, j: usize) -> Array2<Complex64> {
        let mut h = self.h_drift.clone();
        
        for (k, h_k) in self.h_controls.iter().enumerate() {
            let amplitude = pulses[[k, j]];
            h = &h + &(h_k * Complex64::new(amplitude, 0.0));
        }
        
        h
    }

    /// Forward propagation: U_j = U_{j-1} * P_j
    fn forward_propagation(&self, propagators: &[Array2<Complex64>]) -> Vec<Array2<Complex64>> {
        let n_steps = propagators.len();
        let mut forward = Vec::with_capacity(n_steps + 1);
        
        // U_0 = I
        forward.push(Array2::eye(self.dim).mapv(|x: f64| Complex64::new(x, 0.0)));
        
        for j in 0..n_steps {
            let u_prev = &forward[j];
            let u_new = u_prev.dot(&propagators[j]);
            forward.push(u_new);
        }
        
        forward
    }

    /// Backward propagation: V_j = P_{j+1}^† * V_{j+1}
    fn backward_propagation(&self, propagators: &[Array2<Complex64>]) -> Vec<Array2<Complex64>> {
        let n_steps = propagators.len();
        let mut backward = vec![Array2::zeros((self.dim, self.dim)); n_steps + 1];
        
        // V_N = U_target^†
        backward[n_steps] = self.target.t().mapv(|x| x.conj());
        
        for j in (0..n_steps).rev() {
            let p_dag = propagators[j].t().mapv(|x| x.conj());
            backward[j] = p_dag.dot(&backward[j + 1]);
        }
        
        backward
    }

    /// Compute gradients for all control pulses
    fn compute_gradients(
        &self,
        forward: &[Array2<Complex64>],
        backward: &[Array2<Complex64>],
        dt: f64,
    ) -> Array2<f64> {
        let n_controls = self.h_controls.len();
        let n_steps = self.config.n_steps;
        let mut gradients = Array2::zeros((n_controls, n_steps));

        for k in 0..n_controls {
            for j in 0..n_steps {
                // ∂F/∂u_k(j) = Re(Tr(V_j^† * (-i dt H_k) * U_j))
                let h_k = &self.h_controls[k];
                let u_j = &forward[j + 1];
                let v_j = &backward[j + 1];
                
                // Compute -i dt H_k U_j
                let i_dt = Complex64::new(0.0, -dt);
                let term = h_k.dot(u_j) * i_dt;
                
                // Compute Tr(V_j^† * term)
                let v_dag = v_j.t().mapv(|x| x.conj());
                let product = v_dag.dot(&term);
                let trace: Complex64 = (0..self.dim).map(|i| product[[i, i]]).sum();
                
                gradients[[k, j]] = trace.re / (self.dim as f64);
            }
        }

        gradients
    }

    /// Compute fidelity between achieved and target unitary
    fn compute_fidelity(&self, u: &Array2<Complex64>) -> f64 {
        // F = |Tr(U_target^† U)|² / d²
        let u_target_dag = self.target.t().mapv(|x| x.conj());
        let product = u_target_dag.dot(u);
        let trace: Complex64 = (0..self.dim).map(|i| product[[i, i]]).sum();
        let d = self.dim as f64;
        (trace.norm_sqr()) / (d * d)
    }
}

/// Krotov method for optimal control
/// 
/// Uses monotonically convergent algorithm
pub struct KrotovOptimizer {
    config: OptimalControlConfig,
    h_drift: Array2<Complex64>,
    h_controls: Vec<Array2<Complex64>>,
    target_state: Array1<Complex64>,
    initial_state: Array1<Complex64>,
    dim: usize,
}

impl KrotovOptimizer {
    pub fn new(
        config: OptimalControlConfig,
        h_drift: Array2<Complex64>,
        h_controls: Vec<Array2<Complex64>>,
        initial_state: Array1<Complex64>,
        target_state: Array1<Complex64>,
    ) -> Self {
        let dim = h_drift.nrows();
        Self {
            config,
            h_drift,
            h_controls,
            initial_state,
            target_state,
            dim,
        }
    }

    /// Run Krotov optimization
    pub fn optimize(&self) -> OptimalControlResult {
        let n_controls = self.h_controls.len();
        let n_steps = self.config.n_steps;
        let dt = self.config.total_time / n_steps as f64;

        // Initialize pulses
        let mut pulses = Array2::zeros((n_controls, n_steps));
        for i in 0..n_controls {
            for j in 0..n_steps {
                pulses[[i, j]] = 0.1 * (2.0 * rand_float() - 1.0);
            }
        }

        let mut fidelity_history = Vec::new();
        let mut converged = false;

        for _iteration in 0..self.config.max_iterations {
            // Forward propagation with current pulses
            let forward_states = self.forward_propagate(&pulses, dt);
            
            // Compute fidelity
            let final_state = &forward_states[n_steps];
            let fidelity = self.compute_fidelity(final_state);
            fidelity_history.push(fidelity);

            if fidelity > 1.0 - self.config.tolerance {
                converged = true;
                break;
            }

            // Backward propagation
            let backward_states = self.backward_propagate(&pulses, dt);

            // Update pulses using Krotov update rule
            let mut new_pulses = pulses.clone();
            for j in 0..n_steps {
                for k in 0..n_controls {
                    let chi = &backward_states[j];
                    let psi = &forward_states[j];
                    
                    // Krotov update: Δu_k = -Im(⟨χ|H_k|ψ⟩) / λ
                    let h_k_psi = self.h_controls[k].dot(psi);
                    let overlap: Complex64 = chi.iter()
                        .zip(h_k_psi.iter())
                        .map(|(a, b)| a.conj() * b)
                        .sum();
                    
                    let update = -overlap.im / self.config.lambda_reg;
                    new_pulses[[k, j]] = (pulses[[k, j]] + self.config.learning_rate * update)
                        .max(-self.config.max_amplitude)
                        .min(self.config.max_amplitude);
                }
            }
            
            pulses = new_pulses;
        }

        let final_fidelity = *fidelity_history.last().unwrap_or(&0.0);
        let iterations = fidelity_history.len();

        OptimalControlResult {
            pulses,
            fidelity: final_fidelity,
            fidelity_history,
            iterations,
            converged,
        }
    }

    /// Forward propagate state
    fn forward_propagate(&self, pulses: &Array2<f64>, dt: f64) -> Vec<Array1<Complex64>> {
        let n_steps = self.config.n_steps;
        let mut states = Vec::with_capacity(n_steps + 1);
        states.push(self.initial_state.clone());

        for j in 0..n_steps {
            let h = self.total_hamiltonian(pulses, j);
            let u = matrix_exp(&h, -Complex64::new(0.0, dt));
            let new_state = u.dot(&states[j]);
            states.push(new_state);
        }

        states
    }

    /// Backward propagate co-state
    fn backward_propagate(&self, pulses: &Array2<f64>, dt: f64) -> Vec<Array1<Complex64>> {
        let n_steps = self.config.n_steps;
        let mut states = vec![Array1::zeros(self.dim); n_steps + 1];
        
        // Final condition: χ(T) = |ψ_target⟩
        states[n_steps] = self.target_state.clone();

        for j in (0..n_steps).rev() {
            let h = self.total_hamiltonian(pulses, j);
            let u_dag = matrix_exp(&h, Complex64::new(0.0, dt));
            states[j] = u_dag.dot(&states[j + 1]);
        }

        states
    }

    fn total_hamiltonian(&self, pulses: &Array2<f64>, j: usize) -> Array2<Complex64> {
        let mut h = self.h_drift.clone();
        for (k, h_k) in self.h_controls.iter().enumerate() {
            let amplitude = pulses[[k, j]];
            h = &h + &(h_k * Complex64::new(amplitude, 0.0));
        }
        h
    }

    fn compute_fidelity(&self, state: &Array1<Complex64>) -> f64 {
        let overlap: Complex64 = self.target_state.iter()
            .zip(state.iter())
            .map(|(a, b)| a.conj() * b)
            .sum();
        overlap.norm_sqr()
    }
}

/// CRAB (Chopped Random Basis) optimizer
/// 
/// Uses randomized basis functions for pulse parameterization
pub struct CRABOptimizer {
    config: OptimalControlConfig,
    h_drift: Array2<Complex64>,
    h_controls: Vec<Array2<Complex64>>,
    target: Array2<Complex64>,
    dim: usize,
    /// Number of basis functions per control
    n_basis: usize,
}

impl CRABOptimizer {
    pub fn new(
        config: OptimalControlConfig,
        h_drift: Array2<Complex64>,
        h_controls: Vec<Array2<Complex64>>,
        target: Array2<Complex64>,
        n_basis: usize,
    ) -> Self {
        let dim = h_drift.nrows();
        Self {
            config,
            h_drift,
            h_controls,
            target,
            dim,
            n_basis,
        }
    }

    /// Generate pulse from basis coefficients
    fn generate_pulse(&self, coeffs: &Array1<f64>, freqs: &Array1<f64>, t: f64) -> f64 {
        let mut pulse = 0.0;
        for i in 0..self.n_basis {
            let a = coeffs[2 * i];
            let b = coeffs[2 * i + 1];
            let omega = freqs[i];
            pulse += a * (omega * t).cos() + b * (omega * t).sin();
        }
        
        // Apply smooth envelope
        let t_total = self.config.total_time;
        let envelope = (PI * t / t_total).sin().powi(2);
        pulse * envelope
    }

    /// Run CRAB optimization
    pub fn optimize(&self) -> OptimalControlResult {
        let n_controls = self.h_controls.len();
        let n_params = 2 * self.n_basis;
        
        // Random frequencies
        let mut freqs = Vec::new();
        for _ in 0..n_controls {
            let mut f = Array1::zeros(self.n_basis);
            for i in 0..self.n_basis {
                f[i] = (i + 1) as f64 * PI / self.config.total_time * (1.0 + 0.1 * rand_float());
            }
            freqs.push(f);
        }

        // Initialize coefficients
        let mut coeffs: Vec<Array1<f64>> = (0..n_controls)
            .map(|_| Array1::from_elem(n_params, 0.1))
            .collect();

        let mut fidelity_history = Vec::new();
        let mut converged = false;

        for _iteration in 0..self.config.max_iterations {
            // Generate pulses from coefficients
            let pulses = self.coeffs_to_pulses(&coeffs, &freqs);
            
            // Compute fidelity
            let fidelity = self.evaluate_fidelity(&pulses);
            fidelity_history.push(fidelity);

            if fidelity > 1.0 - self.config.tolerance {
                converged = true;
                break;
            }

            // Gradient-free optimization (Nelder-Mead style update)
            for k in 0..n_controls {
                for p in 0..n_params {
                    let delta = 0.01;
                    
                    // Try positive perturbation
                    coeffs[k][p] += delta;
                    let pulses_plus = self.coeffs_to_pulses(&coeffs, &freqs);
                    let f_plus = self.evaluate_fidelity(&pulses_plus);
                    
                    // Try negative perturbation
                    coeffs[k][p] -= 2.0 * delta;
                    let pulses_minus = self.coeffs_to_pulses(&coeffs, &freqs);
                    let f_minus = self.evaluate_fidelity(&pulses_minus);
                    
                    // Restore and update
                    coeffs[k][p] += delta;
                    let grad = (f_plus - f_minus) / (2.0 * delta);
                    coeffs[k][p] += self.config.learning_rate * grad;
                }
            }
        }

        let final_pulses = self.coeffs_to_pulses(&coeffs, &freqs);
        let final_fidelity = *fidelity_history.last().unwrap_or(&0.0);
        let iterations = fidelity_history.len();

        OptimalControlResult {
            pulses: final_pulses,
            fidelity: final_fidelity,
            fidelity_history,
            iterations,
            converged,
        }
    }

    fn coeffs_to_pulses(&self, coeffs: &[Array1<f64>], freqs: &[Array1<f64>]) -> Array2<f64> {
        let n_controls = self.h_controls.len();
        let n_steps = self.config.n_steps;
        let dt = self.config.total_time / n_steps as f64;
        
        let mut pulses = Array2::zeros((n_controls, n_steps));
        for k in 0..n_controls {
            for j in 0..n_steps {
                let t = (j as f64 + 0.5) * dt;
                pulses[[k, j]] = self.generate_pulse(&coeffs[k], &freqs[k], t)
                    .max(-self.config.max_amplitude)
                    .min(self.config.max_amplitude);
            }
        }
        pulses
    }

    fn evaluate_fidelity(&self, pulses: &Array2<f64>) -> f64 {
        let dt = self.config.total_time / self.config.n_steps as f64;
        let mut u = Array2::eye(self.dim).mapv(|x: f64| Complex64::new(x, 0.0));
        
        for j in 0..self.config.n_steps {
            let h = self.total_hamiltonian(pulses, j);
            let p = matrix_exp(&h, -Complex64::new(0.0, dt));
            u = u.dot(&p);
        }
        
        let u_target_dag = self.target.t().mapv(|x| x.conj());
        let product = u_target_dag.dot(&u);
        let trace: Complex64 = (0..self.dim).map(|i| product[[i, i]]).sum();
        let d = self.dim as f64;
        trace.norm_sqr() / (d * d)
    }

    fn total_hamiltonian(&self, pulses: &Array2<f64>, j: usize) -> Array2<Complex64> {
        let mut h = self.h_drift.clone();
        for (k, h_k) in self.h_controls.iter().enumerate() {
            let amplitude = pulses[[k, j]];
            h = &h + &(h_k * Complex64::new(amplitude, 0.0));
        }
        h
    }
}

/// Simple matrix exponential approximation (Taylor series)
fn matrix_exp(h: &Array2<Complex64>, scale: Complex64) -> Array2<Complex64> {
    let dim = h.nrows();
    let mut result = Array2::eye(dim).mapv(|x: f64| Complex64::new(x, 0.0));
    let mut term = result.clone();
    let scaled_h = h * scale;
    
    for n in 1..20 {
        term = term.dot(&scaled_h) / Complex64::new(n as f64, 0.0);
        result = &result + &term;
        
        // Check convergence
        let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
    }
    
    result
}

/// Simple random float [0, 1)
fn rand_float() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    ((seed as f64 * 1.23456789) % 1.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pauli_x() -> Array2<Complex64> {
        let mut m = Array2::zeros((2, 2));
        m[[0, 1]] = Complex64::new(1.0, 0.0);
        m[[1, 0]] = Complex64::new(1.0, 0.0);
        m
    }

    fn pauli_z() -> Array2<Complex64> {
        let mut m = Array2::zeros((2, 2));
        m[[0, 0]] = Complex64::new(1.0, 0.0);
        m[[1, 1]] = Complex64::new(-1.0, 0.0);
        m
    }

    #[test]
    fn test_grape_creation() {
        let config = OptimalControlConfig::default();
        let h_drift = pauli_z() * Complex64::new(0.5, 0.0);
        let h_controls = vec![pauli_x()];
        let target = pauli_x();  // X gate
        
        let optimizer = GRAPEOptimizer::new(config, h_drift, h_controls, target);
        assert_eq!(optimizer.dim, 2);
    }

    #[test]
    fn test_grape_optimization() {
        let config = OptimalControlConfig {
            n_steps: 50,
            total_time: 5.0,
            max_iterations: 100,
            tolerance: 0.1,
            learning_rate: 0.1,
            max_amplitude: 2.0,
            lambda_reg: 0.001,
        };
        
        let h_drift = pauli_z() * Complex64::new(0.5, 0.0);
        let h_controls = vec![pauli_x()];
        
        // Target: identity (trivial case)
        let target = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        
        let optimizer = GRAPEOptimizer::new(config, h_drift, h_controls, target);
        let result = optimizer.optimize();
        
        assert!(result.fidelity > 0.0);
        assert!(!result.fidelity_history.is_empty());
    }

    #[test]
    fn test_krotov_creation() {
        let config = OptimalControlConfig::default();
        let h_drift = pauli_z() * Complex64::new(0.5, 0.0);
        let h_controls = vec![pauli_x()];
        
        let initial = Array1::from_vec(vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)]);
        let target = Array1::from_vec(vec![Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0)]);
        
        let optimizer = KrotovOptimizer::new(config, h_drift, h_controls, initial, target);
        assert_eq!(optimizer.dim, 2);
    }

    #[test]
    fn test_krotov_optimization() {
        let config = OptimalControlConfig {
            n_steps: 50,
            total_time: 5.0,
            max_iterations: 50,
            tolerance: 0.1,
            learning_rate: 0.5,
            max_amplitude: 2.0,
            lambda_reg: 0.1,
        };
        
        let h_drift = pauli_z() * Complex64::new(0.1, 0.0);
        let h_controls = vec![pauli_x()];
        
        // |0⟩ → |0⟩ (trivial)
        let initial = Array1::from_vec(vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)]);
        let target = initial.clone();
        
        let optimizer = KrotovOptimizer::new(config, h_drift, h_controls, initial, target);
        let result = optimizer.optimize();
        
        assert!(result.fidelity > 0.5);
    }

    #[test]
    fn test_crab_creation() {
        let config = OptimalControlConfig::default();
        let h_drift = pauli_z() * Complex64::new(0.5, 0.0);
        let h_controls = vec![pauli_x()];
        let target = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        
        let optimizer = CRABOptimizer::new(config, h_drift, h_controls, target, 5);
        assert_eq!(optimizer.dim, 2);
        assert_eq!(optimizer.n_basis, 5);
    }

    #[test]
    fn test_matrix_exp() {
        // exp(0) = I
        let h = Array2::zeros((2, 2));
        let result = matrix_exp(&h, Complex64::new(1.0, 0.0));
        
        assert!((result[[0, 0]].re - 1.0).abs() < 1e-10);
        assert!((result[[1, 1]].re - 1.0).abs() < 1e-10);
        assert!(result[[0, 1]].norm() < 1e-10);
    }

    #[test]
    fn test_optimal_control_result() {
        let result = OptimalControlResult {
            pulses: Array2::zeros((1, 10)),
            fidelity: 0.95,
            fidelity_history: vec![0.5, 0.7, 0.9, 0.95],
            iterations: 4,
            converged: false,
        };
        
        assert_eq!(result.iterations, 4);
        assert!(!result.converged);
    }
}
