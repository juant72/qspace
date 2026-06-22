//! Quantum measurement with real projective collapse
//!
//! Implements proper quantum measurement including:
//! - Projective measurements in computational basis
//! - POVM measurements
//! - Weak measurements
//! - Measurement backaction

use ndarray::Array2;
use num_complex::Complex64;
use rand::Rng;

/// Result of a quantum measurement
#[derive(Debug, Clone)]
pub struct MeasurementResult {
    /// The measured outcome (index)
    pub outcome: usize,
    /// Probability of this outcome
    pub probability: f64,
    /// Post-measurement state (density matrix)
    pub post_state: Array2<Complex64>,
}

/// Quantum measurement operator
pub struct QuantumMeasurement {
    /// Random number generator
    rng: rand::rngs::ThreadRng,
}

impl QuantumMeasurement {
    /// Create a new measurement operator
    pub fn new() -> Self {
        Self {
            rng: rand::thread_rng(),
        }
    }
    
    /// Perform projective measurement in computational basis for a single mode
    /// 
    /// For a mode with dimension d, measures in the basis {|0⟩, |1⟩, ..., |d-1⟩}
    /// Returns the outcome and collapses the state
    pub fn measure_mode(
        &mut self,
        rho: &Array2<Complex64>,
        mode_dims: &[usize],
        mode_idx: usize,
    ) -> MeasurementResult {
        let mode_dim = mode_dims[mode_idx];
        let total_dim: usize = mode_dims.iter().product();
        
        // Calculate probabilities for each outcome
        let mut probabilities = vec![0.0; mode_dim];
        
        for outcome in 0..mode_dim {
            // Build projector P_outcome = |outcome⟩⟨outcome| ⊗ I_rest
            let projector = build_mode_projector(mode_dims, mode_idx, outcome);
            
            // p(outcome) = Tr(P_outcome ρ)
            let p_rho = projector.dot(rho);
            let prob: f64 = (0..total_dim).map(|i| p_rho[[i, i]].re).sum();
            probabilities[outcome] = prob.max(0.0); // Ensure non-negative
        }
        
        // Normalize probabilities
        let total_prob: f64 = probabilities.iter().sum();
        if total_prob > 1e-15 {
            for p in &mut probabilities {
                *p /= total_prob;
            }
        }
        
        // Sample outcome according to probabilities
        let outcome = self.sample_outcome(&probabilities);
        let probability = probabilities[outcome];
        
        // Collapse state: ρ' = P_outcome ρ P_outcome / p(outcome)
        let projector = build_mode_projector(mode_dims, mode_idx, outcome);
        let mut post_state = projector.dot(rho).dot(&projector);
        
        // Normalize
        if probability > 1e-15 {
            post_state.mapv_inplace(|x| x / Complex64::new(probability, 0.0));
        }
        
        MeasurementResult {
            outcome,
            probability,
            post_state,
        }
    }
    
    /// Perform projective measurement on multiple modes simultaneously
    pub fn measure_modes(
        &mut self,
        rho: &Array2<Complex64>,
        mode_dims: &[usize],
        mode_indices: &[usize],
    ) -> Vec<MeasurementResult> {
        let mut current_rho = rho.clone();
        let mut results = Vec::new();
        
        for &mode_idx in mode_indices {
            let result = self.measure_mode(&current_rho, mode_dims, mode_idx);
            current_rho = result.post_state.clone();
            results.push(result);
        }
        
        results
    }
    
    /// Perform POVM measurement
    /// 
    /// POVM elements {E_k} satisfy Σ E_k = I and E_k ≥ 0
    /// Probability p(k) = Tr(E_k ρ)
    pub fn measure_povm(
        &mut self,
        rho: &Array2<Complex64>,
        povm_elements: &[Array2<Complex64>],
    ) -> (usize, f64) {
        let dim = rho.nrows();
        
        // Calculate probabilities
        let mut probabilities: Vec<f64> = povm_elements
            .iter()
            .map(|e| {
                let e_rho = e.dot(rho);
                let prob: f64 = (0..dim).map(|i| e_rho[[i, i]].re).sum();
                prob.max(0.0)
            })
            .collect();
        
        // Normalize
        let total: f64 = probabilities.iter().sum();
        if total > 1e-15 {
            for p in &mut probabilities {
                *p /= total;
            }
        }
        
        let outcome = self.sample_outcome(&probabilities);
        (outcome, probabilities[outcome])
    }
    
    /// Perform weak measurement with measurement strength parameter
    /// 
    /// Weak measurements partially collapse the state, allowing
    /// extraction of information with less disturbance
    pub fn weak_measure(
        &mut self,
        rho: &Array2<Complex64>,
        observable: &Array2<Complex64>,
        strength: f64,
    ) -> (f64, Array2<Complex64>) {
        let dim = rho.nrows();
        
        // Weak measurement operator: M = I + ε*A where ε is small
        let diag_vec: ndarray::Array1<Complex64> = ndarray::Array1::from_elem(dim, Complex64::new(1.0, 0.0));
        let eye = Array2::from_diag(&diag_vec);
        let m = &eye + &observable.mapv(|x| x * Complex64::new(strength, 0.0));
        let m_dag = m.t().mapv(|x| x.conj());
        
        // Post-measurement state (unnormalized): ρ' = M ρ M†
        let post_unnorm = m.dot(rho).dot(&m_dag);
        
        // Normalization factor = Tr(M†M ρ)
        let m_dag_m = m_dag.dot(&m);
        let norm_factor: f64 = (0..dim)
            .map(|i| m_dag_m.dot(rho)[[i, i]].re)
            .sum();
        
        // Weak value approximation: ⟨A⟩_weak ≈ Tr(Aρ) + O(ε)
        let weak_value: f64 = (0..dim)
            .map(|i| observable.dot(rho)[[i, i]].re)
            .sum();
        
        // Normalize post-measurement state
        let post_state = if norm_factor > 1e-15 {
            post_unnorm.mapv(|x| x / Complex64::new(norm_factor, 0.0))
        } else {
            post_unnorm
        };
        
        (weak_value, post_state)
    }
    
    /// Sample an outcome according to probability distribution
    fn sample_outcome(&mut self, probabilities: &[f64]) -> usize {
        let r: f64 = self.rng.r#gen();
        let mut cumulative = 0.0;
        
        for (i, &p) in probabilities.iter().enumerate() {
            cumulative += p;
            if r < cumulative {
                return i;
            }
        }
        
        // Fallback to last outcome (handles numerical precision issues)
        probabilities.len() - 1
    }
}

impl Default for QuantumMeasurement {
    fn default() -> Self {
        Self::new()
    }
}

/// Build projector onto a specific outcome for a single mode
/// P = I ⊗ ... ⊗ |outcome⟩⟨outcome| ⊗ ... ⊗ I
fn build_mode_projector(
    mode_dims: &[usize],
    mode_idx: usize,
    outcome: usize,
) -> Array2<Complex64> {
    let total_dim: usize = mode_dims.iter().product();
    let mut projector = Array2::zeros((total_dim, total_dim));
    
    for flat_i in 0..total_dim {
        let multi_i = flat_to_multi(flat_i, mode_dims);
        
        // Only non-zero if mode has the measured outcome
        if multi_i[mode_idx] == outcome {
            for flat_j in 0..total_dim {
                let multi_j = flat_to_multi(flat_j, mode_dims);
                
                // Check if all indices match (projector is diagonal in full basis
                // but only for states with correct mode value)
                if multi_j[mode_idx] == outcome {
                    // Check other modes match
                    let mut same = true;
                    for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                        if k != mode_idx && mi != mj {
                            same = false;
                            break;
                        }
                    }
                    
                    if same && multi_i == multi_j {
                        projector[[flat_i, flat_j]] = Complex64::new(1.0, 0.0);
                    }
                }
            }
        }
    }
    
    projector
}

fn flat_to_multi(flat: usize, dims: &[usize]) -> Vec<usize> {
    let mut indices = vec![0; dims.len()];
    let mut remaining = flat;
    for i in (0..dims.len()).rev() {
        indices[i] = remaining % dims[i];
        remaining /= dims[i];
    }
    indices
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_measure_pure_state() {
        // |0⟩ state should always measure 0
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let mut measurement = QuantumMeasurement::new();
        let result = measurement.measure_mode(&rho, &[2], 0);
        
        assert_eq!(result.outcome, 0);
        assert!((result.probability - 1.0).abs() < 1e-10);
    }
    
    #[test]
    fn test_measure_superposition() {
        // |+⟩ = (|0⟩ + |1⟩)/√2 should give 50/50
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[0, 1]] = Complex64::new(0.5, 0.0);
        rho[[1, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let mut measurement = QuantumMeasurement::new();
        
        // Run many measurements and check statistics
        let mut counts = [0, 0];
        let n_trials = 1000;
        
        for _ in 0..n_trials {
            let result = measurement.measure_mode(&rho, &[2], 0);
            counts[result.outcome] += 1;
        }
        
        // Should be roughly 50/50 (allow 10% deviation)
        let ratio = counts[0] as f64 / n_trials as f64;
        assert!(ratio > 0.4 && ratio < 0.6, "Got ratio {}", ratio);
    }
    
    #[test]
    fn test_measurement_collapse() {
        // After measuring |+⟩ and getting 0, state should be |0⟩
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[0, 1]] = Complex64::new(0.5, 0.0);
        rho[[1, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let mut measurement = QuantumMeasurement::new();
        
        // Keep measuring until we get outcome 0
        loop {
            let result = measurement.measure_mode(&rho, &[2], 0);
            if result.outcome == 0 {
                // Post-measurement state should be |0⟩⟨0|
                assert!((result.post_state[[0, 0]].re - 1.0).abs() < 1e-10);
                assert!(result.post_state[[1, 1]].norm() < 1e-10);
                assert!(result.post_state[[0, 1]].norm() < 1e-10);
                assert!(result.post_state[[1, 0]].norm() < 1e-10);
                break;
            }
        }
    }
    
    #[test]
    fn test_two_mode_measurement() {
        // Bell state |00⟩ + |11⟩ / √2
        // Measuring first qubit should collapse second
        let mut rho = Array2::zeros((4, 4));
        rho[[0, 0]] = Complex64::new(0.5, 0.0); // |00⟩⟨00|
        rho[[0, 3]] = Complex64::new(0.5, 0.0); // |00⟩⟨11|
        rho[[3, 0]] = Complex64::new(0.5, 0.0); // |11⟩⟨00|
        rho[[3, 3]] = Complex64::new(0.5, 0.0); // |11⟩⟨11|
        
        let mut measurement = QuantumMeasurement::new();
        let mode_dims = vec![2, 2];
        
        // Measure first mode
        let result = measurement.measure_mode(&rho, &mode_dims, 0);
        
        // If we got 0, second mode should also be 0
        // If we got 1, second mode should also be 1
        let second_result = measurement.measure_mode(&result.post_state, &mode_dims, 1);
        
        assert_eq!(result.outcome, second_result.outcome, 
                   "Bell state correlation violated");
    }
}
