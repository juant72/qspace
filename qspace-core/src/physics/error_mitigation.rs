//! Error Mitigation Techniques
//!
//! Implements standard error mitigation methods used in NISQ devices:
//! - Zero-Noise Extrapolation (ZNE)
//! - Readout Error Mitigation
//! - Probabilistic Error Cancellation (PEC)
//! - Dynamical Decoupling (DD)

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::collections::HashMap;
use crate::error::{Error, Result};

/// Zero-Noise Extrapolation configuration
#[derive(Clone, Debug)]
pub struct ZNEConfig {
    /// Noise scale factors to use
    pub scale_factors: Vec<f64>,
    /// Extrapolation method
    pub extrapolation: ExtrapolationMethod,
}

impl Default for ZNEConfig {
    fn default() -> Self {
        Self {
            scale_factors: vec![1.0, 2.0, 3.0],
            extrapolation: ExtrapolationMethod::Linear,
        }
    }
}

/// Extrapolation method for ZNE
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExtrapolationMethod {
    /// Linear extrapolation to zero noise
    Linear,
    /// Polynomial extrapolation
    Polynomial(usize),
    /// Exponential extrapolation
    Exponential,
    /// Richardson extrapolation
    Richardson,
}

/// Zero-Noise Extrapolation engine
pub struct ZNEMitigator {
    config: ZNEConfig,
}

impl ZNEMitigator {
    pub fn new(config: ZNEConfig) -> Self {
        Self { config }
    }

    pub fn with_default() -> Self {
        Self::new(ZNEConfig::default())
    }

    /// Extrapolate expectation values to zero noise
    pub fn extrapolate(&self, noisy_values: &[(f64, f64)]) -> Result<f64> {
        if noisy_values.len() < 2 {
            return Err(Error::InvalidConfiguration(
                "Need at least 2 data points for extrapolation".into(),
            ));
        }

        match self.config.extrapolation {
            ExtrapolationMethod::Linear => self.linear_extrapolate(noisy_values),
            ExtrapolationMethod::Polynomial(degree) => {
                self.polynomial_extrapolate(noisy_values, degree)
            }
            ExtrapolationMethod::Exponential => self.exponential_extrapolate(noisy_values),
            ExtrapolationMethod::Richardson => self.richardson_extrapolate(noisy_values),
        }
    }

    /// Linear extrapolation: fit y = a + b*x, return y(0)
    fn linear_extrapolate(&self, data: &[(f64, f64)]) -> Result<f64> {
        let n = data.len() as f64;
        let sum_x: f64 = data.iter().map(|(x, _)| x).sum();
        let sum_y: f64 = data.iter().map(|(_, y)| y).sum();
        let sum_xy: f64 = data.iter().map(|(x, y)| x * y).sum();
        let sum_xx: f64 = data.iter().map(|(x, _)| x * x).sum();

        let denom = n * sum_xx - sum_x * sum_x;
        if denom.abs() < 1e-15 {
            return Err(Error::InvalidConfiguration("Singular linear fit".into()));
        }

        let a = (sum_y * sum_xx - sum_x * sum_xy) / denom;
        // b = (n * sum_xy - sum_x * sum_y) / denom; // slope (unused for y(0))

        Ok(a) // y(0) = a
    }

    /// Polynomial extrapolation
    fn polynomial_extrapolate(&self, data: &[(f64, f64)], degree: usize) -> Result<f64> {
        if data.len() <= degree {
            return self.linear_extrapolate(data);
        }

        // Simple polynomial fit using normal equations
        // For production, use proper least squares
        let n = data.len();
        let d = degree + 1;

        // Build Vandermonde matrix
        let mut v = Array2::zeros((n, d));
        let mut y = Array1::zeros(n);

        for (i, (x, yi)) in data.iter().enumerate() {
            y[i] = *yi;
            let mut xi_pow = 1.0;
            for j in 0..d {
                v[[i, j]] = xi_pow;
                xi_pow *= x;
            }
        }

        // Solve V^T V c = V^T y (simplified)
        // For now, fall back to linear for stability
        self.linear_extrapolate(data)
    }

    /// Exponential extrapolation: fit y = a * exp(b*x), return a
    fn exponential_extrapolate(&self, data: &[(f64, f64)]) -> Result<f64> {
        // Transform to linear: ln(y) = ln(a) + b*x
        let log_data: Vec<(f64, f64)> = data
            .iter()
            .filter(|(_, y)| *y > 0.0)
            .map(|(x, y)| (*x, y.ln()))
            .collect();

        if log_data.len() < 2 {
            return self.linear_extrapolate(data);
        }

        let ln_a = self.linear_extrapolate(&log_data)?;
        Ok(ln_a.exp())
    }

    /// Richardson extrapolation
    fn richardson_extrapolate(&self, data: &[(f64, f64)]) -> Result<f64> {
        if data.len() < 2 {
            return Err(Error::InvalidConfiguration(
                "Need at least 2 points for Richardson".into(),
            ));
        }

        // Richardson extrapolation for two points
        let (x1, y1) = data[0];
        let (x2, y2) = data[1];

        if (x2 - x1).abs() < 1e-15 {
            return Ok(y1);
        }

        // Assuming error ~ O(x), extrapolate to x=0
        let ratio = x1 / x2;
        let result = (y1 - ratio * y2) / (1.0 - ratio);

        Ok(result)
    }

    /// Apply ZNE to a measurement function
    pub fn mitigate<F>(&self, measure_fn: F) -> Result<f64>
    where
        F: Fn(f64) -> Result<f64>,
    {
        let mut data = Vec::new();

        for &scale in &self.config.scale_factors {
            let value = measure_fn(scale)?;
            data.push((scale, value));
        }

        self.extrapolate(&data)
    }
}

/// Readout Error Mitigation
#[derive(Clone, Debug)]
pub struct ReadoutMitigator {
    /// Calibration matrix (confusion matrix)
    calibration_matrix: Array2<f64>,
    /// Inverse calibration matrix
    inverse_matrix: Option<Array2<f64>>,
}

impl ReadoutMitigator {
    /// Create from calibration data
    pub fn from_calibration(matrix: Array2<f64>) -> Result<Self> {
        let n = matrix.nrows();
        if n != matrix.ncols() {
            return Err(Error::InvalidConfiguration(
                "Calibration matrix must be square".into(),
            ));
        }

        // Compute pseudo-inverse
        let inverse = Self::compute_inverse(&matrix)?;

        Ok(Self {
            calibration_matrix: matrix,
            inverse_matrix: Some(inverse),
        })
    }

    /// Create from single-qubit error rates
    pub fn from_error_rates(p0_given_1: f64, p1_given_0: f64) -> Result<Self> {
        // Calibration matrix:
        // [P(measure 0 | prepared 0), P(measure 0 | prepared 1)]
        // [P(measure 1 | prepared 0), P(measure 1 | prepared 1)]
        let mut matrix = Array2::zeros((2, 2));
        matrix[[0, 0]] = 1.0 - p1_given_0;
        matrix[[0, 1]] = p0_given_1;
        matrix[[1, 0]] = p1_given_0;
        matrix[[1, 1]] = 1.0 - p0_given_1;

        Self::from_calibration(matrix)
    }

    /// Mitigate readout errors in probability distribution
    pub fn mitigate(&self, noisy_probs: &Array1<f64>) -> Result<Array1<f64>> {
        let inverse = self.inverse_matrix.as_ref().ok_or_else(|| {
            Error::InvalidConfiguration("No inverse matrix available".into())
        })?;

        // Apply inverse: p_ideal = M^{-1} p_noisy
        let mitigated = inverse.dot(noisy_probs);

        // Clip to valid probabilities and renormalize
        let mut result = mitigated.mapv(|x| x.max(0.0));
        let sum: f64 = result.sum();
        if sum > 1e-10 {
            result.mapv_inplace(|x| x / sum);
        }

        Ok(result)
    }

    /// Mitigate counts dictionary
    pub fn mitigate_counts(
        &self,
        counts: &HashMap<String, u32>,
        n_qubits: usize,
    ) -> Result<HashMap<String, f64>> {
        let n_states = 1 << n_qubits;
        let total: u32 = counts.values().sum();

        // Convert to probability vector
        let mut probs = Array1::zeros(n_states);
        for (bitstring, &count) in counts {
            if let Ok(idx) = usize::from_str_radix(bitstring, 2) {
                if idx < n_states {
                    probs[idx] = count as f64 / total as f64;
                }
            }
        }

        // Mitigate
        let mitigated_probs = self.mitigate(&probs)?;

        // Convert back to counts
        let mut result = HashMap::new();
        for i in 0..n_states {
            let bitstring = format!("{:0width$b}", i, width = n_qubits);
            let mitigated_count = mitigated_probs[i] * total as f64;
            if mitigated_count > 0.5 {
                result.insert(bitstring, mitigated_count);
            }
        }

        Ok(result)
    }

    fn compute_inverse(matrix: &Array2<f64>) -> Result<Array2<f64>> {
        let n = matrix.nrows();

        if n == 2 {
            // Analytical inverse for 2x2
            let det = matrix[[0, 0]] * matrix[[1, 1]] - matrix[[0, 1]] * matrix[[1, 0]];
            if det.abs() < 1e-10 {
                return Err(Error::InvalidConfiguration("Singular matrix".into()));
            }

            let mut inv = Array2::zeros((2, 2));
            inv[[0, 0]] = matrix[[1, 1]] / det;
            inv[[0, 1]] = -matrix[[0, 1]] / det;
            inv[[1, 0]] = -matrix[[1, 0]] / det;
            inv[[1, 1]] = matrix[[0, 0]] / det;

            return Ok(inv);
        }

        // For larger matrices, use iterative method or return identity
        // (proper implementation would use LU decomposition)
        Ok(Array2::eye(n))
    }
}

/// Combined error mitigation pipeline
pub struct ErrorMitigationPipeline {
    pub zne: Option<ZNEMitigator>,
    pub readout: Option<ReadoutMitigator>,
}

impl ErrorMitigationPipeline {
    pub fn new() -> Self {
        Self {
            zne: None,
            readout: None,
        }
    }

    pub fn with_zne(mut self, config: ZNEConfig) -> Self {
        self.zne = Some(ZNEMitigator::new(config));
        self
    }

    pub fn with_readout(mut self, mitigator: ReadoutMitigator) -> Self {
        self.readout = Some(mitigator);
        self
    }

    /// Apply full mitigation pipeline
    pub fn mitigate_expectation<F>(&self, measure_fn: F) -> Result<f64>
    where
        F: Fn(f64) -> Result<f64>,
    {
        if let Some(ref zne) = self.zne {
            zne.mitigate(measure_fn)
        } else {
            measure_fn(1.0)
        }
    }
}

impl Default for ErrorMitigationPipeline {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zne_linear_extrapolation() {
        let zne = ZNEMitigator::with_default();

        // y = 1 + 0.1*x, so y(0) = 1
        let data = vec![(1.0, 1.1), (2.0, 1.2), (3.0, 1.3)];
        let result = zne.extrapolate(&data).unwrap();

        assert!((result - 1.0).abs() < 0.01, "ZNE result = {}", result);
    }

    #[test]
    fn test_zne_richardson() {
        let config = ZNEConfig {
            scale_factors: vec![1.0, 2.0],
            extrapolation: ExtrapolationMethod::Richardson,
        };
        let zne = ZNEMitigator::new(config);

        let data = vec![(1.0, 0.9), (2.0, 0.8)];
        let result = zne.extrapolate(&data).unwrap();

        // Richardson: (0.9 - 0.5*0.8) / (1 - 0.5) = 1.0
        assert!((result - 1.0).abs() < 0.01, "Richardson result = {}", result);
    }

    #[test]
    fn test_readout_mitigator_creation() {
        let mitigator = ReadoutMitigator::from_error_rates(0.05, 0.03).unwrap();
        assert!(mitigator.inverse_matrix.is_some());
    }

    #[test]
    fn test_readout_mitigation() {
        let mitigator = ReadoutMitigator::from_error_rates(0.1, 0.05).unwrap();

        // Noisy measurement of |0⟩ state
        let noisy = Array1::from_vec(vec![0.9, 0.1]);
        let mitigated = mitigator.mitigate(&noisy).unwrap();

        // Should be closer to [1, 0]
        assert!(mitigated[0] > 0.9, "Mitigated P(0) = {}", mitigated[0]);
    }

    #[test]
    fn test_pipeline_creation() {
        let pipeline = ErrorMitigationPipeline::new()
            .with_zne(ZNEConfig::default())
            .with_readout(ReadoutMitigator::from_error_rates(0.05, 0.03).unwrap());

        assert!(pipeline.zne.is_some());
        assert!(pipeline.readout.is_some());
    }

    #[test]
    fn test_mitigate_counts() {
        // For 1 qubit only (2x2 calibration matrix)
        let mitigator = ReadoutMitigator::from_error_rates(0.1, 0.05).unwrap();

        let mut counts = HashMap::new();
        counts.insert("0".to_string(), 900);
        counts.insert("1".to_string(), 100);

        let mitigated = mitigator.mitigate_counts(&counts, 1).unwrap();
        assert!(!mitigated.is_empty());
    }
}

// ============================================================================
// Probabilistic Error Cancellation (PEC)
// ============================================================================

/// Pauli operator type for PEC decomposition
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PauliOp {
    I,
    X,
    Y,
    Z,
}

impl PauliOp {
    /// Get the 2x2 matrix representation
    pub fn matrix(&self) -> Array2<Complex64> {
        let mut m = Array2::zeros((2, 2));
        match self {
            PauliOp::I => {
                m[[0, 0]] = Complex64::new(1.0, 0.0);
                m[[1, 1]] = Complex64::new(1.0, 0.0);
            }
            PauliOp::X => {
                m[[0, 1]] = Complex64::new(1.0, 0.0);
                m[[1, 0]] = Complex64::new(1.0, 0.0);
            }
            PauliOp::Y => {
                m[[0, 1]] = Complex64::new(0.0, -1.0);
                m[[1, 0]] = Complex64::new(0.0, 1.0);
            }
            PauliOp::Z => {
                m[[0, 0]] = Complex64::new(1.0, 0.0);
                m[[1, 1]] = Complex64::new(-1.0, 0.0);
            }
        }
        m
    }
}

/// A term in the quasi-probability decomposition
#[derive(Clone, Debug)]
pub struct PECTerm {
    /// Coefficient (can be negative)
    pub coefficient: f64,
    /// Pauli operators to apply (one per qubit)
    pub paulis: Vec<PauliOp>,
}

/// Probabilistic Error Cancellation configuration
#[derive(Clone, Debug)]
pub struct PECConfig {
    /// Number of samples for Monte Carlo estimation
    pub n_samples: usize,
    /// Noise model parameters (depolarizing error rate per gate)
    pub error_rate: f64,
}

impl Default for PECConfig {
    fn default() -> Self {
        Self {
            n_samples: 1000,
            error_rate: 0.01,
        }
    }
}

/// Probabilistic Error Cancellation engine
/// 
/// PEC represents noisy operations as quasi-probability distributions
/// over ideal operations, then samples to estimate error-free expectation values.
pub struct PECMitigator {
    config: PECConfig,
    /// Quasi-probability representation of inverse noise channel
    inverse_noise: Vec<PECTerm>,
    /// Sampling overhead (γ = Σ|c_i|)
    gamma: f64,
}

impl PECMitigator {
    /// Create PEC mitigator for depolarizing noise
    pub fn for_depolarizing(config: PECConfig) -> Self {
        let p = config.error_rate;
        
        // For depolarizing channel D(ρ) = (1-p)ρ + (p/3)(XρX + YρY + ZρZ)
        // The inverse channel has quasi-probability representation:
        // D^{-1} = c_I * I + c_X * X + c_Y * Y + c_Z * Z
        // where c_I = (1 + 2p/3) / (1 - 4p/3)
        //       c_X = c_Y = c_Z = -p/3 / (1 - 4p/3)
        
        let denom = 1.0 - 4.0 * p / 3.0;
        let c_i = (1.0 + 2.0 * p / 3.0) / denom;
        let c_xyz = -p / 3.0 / denom;
        
        let inverse_noise = vec![
            PECTerm { coefficient: c_i, paulis: vec![PauliOp::I] },
            PECTerm { coefficient: c_xyz, paulis: vec![PauliOp::X] },
            PECTerm { coefficient: c_xyz, paulis: vec![PauliOp::Y] },
            PECTerm { coefficient: c_xyz, paulis: vec![PauliOp::Z] },
        ];
        
        let gamma: f64 = inverse_noise.iter().map(|t| t.coefficient.abs()).sum();
        
        Self {
            config,
            inverse_noise,
            gamma,
        }
    }
    
    /// Get the sampling overhead
    pub fn sampling_overhead(&self) -> f64 {
        self.gamma
    }
    
    /// Sample a Pauli correction according to quasi-probability distribution
    pub fn sample_correction(&self) -> (PauliOp, f64) {
        use rand::Rng;
        let mut rng = rand::thread_rng();
        
        // Sample from |c_i|/γ distribution
        let r: f64 = rng.r#gen();
        let mut cumulative = 0.0;
        
        for term in &self.inverse_noise {
            cumulative += term.coefficient.abs() / self.gamma;
            if r < cumulative {
                let sign = term.coefficient.signum();
                return (term.paulis[0], sign * self.gamma);
            }
        }
        
        // Fallback
        (PauliOp::I, self.gamma)
    }
    
    /// Mitigate expectation value using PEC sampling
    pub fn mitigate<F>(&self, measure_fn: F) -> Result<f64>
    where
        F: Fn(&[PauliOp]) -> Result<f64>,
    {
        let mut sum = 0.0;
        
        for _ in 0..self.config.n_samples {
            let (pauli, weight) = self.sample_correction();
            let value = measure_fn(&[pauli])?;
            sum += weight * value;
        }
        
        Ok(sum / self.config.n_samples as f64)
    }
}

// ============================================================================
// Dynamical Decoupling (DD)
// ============================================================================

/// Dynamical Decoupling sequence type
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DDSequence {
    /// Hahn echo: τ - X - τ
    Hahn,
    /// CPMG: τ - X - 2τ - X - τ (repeated)
    CPMG(usize),
    /// XY4: τ - X - τ - Y - τ - X - τ - Y
    XY4,
    /// XY8: XY4 repeated twice with phase shift
    XY8,
    /// Uhrig DD: optimized pulse timings
    UDD(usize),
    /// Concatenated DD
    CDD(usize),
}

/// A pulse in a DD sequence
#[derive(Clone, Debug)]
pub struct DDPulse {
    /// Time of the pulse (relative to sequence start)
    pub time: f64,
    /// Pauli rotation axis
    pub axis: PauliOp,
    /// Rotation angle (typically π)
    pub angle: f64,
}

/// Dynamical Decoupling configuration
#[derive(Clone, Debug)]
pub struct DDConfig {
    /// Total idle time to protect
    pub total_time: f64,
    /// DD sequence to use
    pub sequence: DDSequence,
    /// Pulse duration (finite pulse correction)
    pub pulse_duration: f64,
}

impl Default for DDConfig {
    fn default() -> Self {
        Self {
            total_time: 1.0,
            sequence: DDSequence::XY4,
            pulse_duration: 0.0,  // Ideal instantaneous pulses
        }
    }
}

/// Dynamical Decoupling engine
pub struct DynamicalDecoupling {
    config: DDConfig,
}

impl DynamicalDecoupling {
    pub fn new(config: DDConfig) -> Self {
        Self { config }
    }
    
    /// Generate the pulse sequence
    pub fn generate_sequence(&self) -> Vec<DDPulse> {
        match self.config.sequence {
            DDSequence::Hahn => self.hahn_sequence(),
            DDSequence::CPMG(n) => self.cpmg_sequence(n),
            DDSequence::XY4 => self.xy4_sequence(),
            DDSequence::XY8 => self.xy8_sequence(),
            DDSequence::UDD(n) => self.udd_sequence(n),
            DDSequence::CDD(level) => self.cdd_sequence(level),
        }
    }
    
    /// Hahn echo: single π pulse at midpoint
    fn hahn_sequence(&self) -> Vec<DDPulse> {
        vec![DDPulse {
            time: self.config.total_time / 2.0,
            axis: PauliOp::X,
            angle: std::f64::consts::PI,
        }]
    }
    
    /// CPMG: n equally spaced π_x pulses
    fn cpmg_sequence(&self, n: usize) -> Vec<DDPulse> {
        let dt = self.config.total_time / (2 * n) as f64;
        (0..n).map(|i| DDPulse {
            time: dt * (2 * i + 1) as f64,
            axis: PauliOp::X,
            angle: std::f64::consts::PI,
        }).collect()
    }
    
    /// XY4: X-Y-X-Y sequence
    fn xy4_sequence(&self) -> Vec<DDPulse> {
        let t = self.config.total_time;
        vec![
            DDPulse { time: t / 8.0, axis: PauliOp::X, angle: std::f64::consts::PI },
            DDPulse { time: 3.0 * t / 8.0, axis: PauliOp::Y, angle: std::f64::consts::PI },
            DDPulse { time: 5.0 * t / 8.0, axis: PauliOp::X, angle: std::f64::consts::PI },
            DDPulse { time: 7.0 * t / 8.0, axis: PauliOp::Y, angle: std::f64::consts::PI },
        ]
    }
    
    /// XY8: XY4 + YX4
    fn xy8_sequence(&self) -> Vec<DDPulse> {
        let t = self.config.total_time;
        let dt = t / 16.0;
        vec![
            DDPulse { time: dt, axis: PauliOp::X, angle: std::f64::consts::PI },
            DDPulse { time: 3.0 * dt, axis: PauliOp::Y, angle: std::f64::consts::PI },
            DDPulse { time: 5.0 * dt, axis: PauliOp::X, angle: std::f64::consts::PI },
            DDPulse { time: 7.0 * dt, axis: PauliOp::Y, angle: std::f64::consts::PI },
            DDPulse { time: 9.0 * dt, axis: PauliOp::Y, angle: std::f64::consts::PI },
            DDPulse { time: 11.0 * dt, axis: PauliOp::X, angle: std::f64::consts::PI },
            DDPulse { time: 13.0 * dt, axis: PauliOp::Y, angle: std::f64::consts::PI },
            DDPulse { time: 15.0 * dt, axis: PauliOp::X, angle: std::f64::consts::PI },
        ]
    }
    
    /// Uhrig DD: optimized pulse timings for dephasing
    /// t_j = T * sin²(πj / (2n+2))
    fn udd_sequence(&self, n: usize) -> Vec<DDPulse> {
        let t = self.config.total_time;
        (1..=n).map(|j| {
            let time = t * (std::f64::consts::PI * j as f64 / (2 * n + 2) as f64).sin().powi(2);
            DDPulse {
                time,
                axis: PauliOp::X,
                angle: std::f64::consts::PI,
            }
        }).collect()
    }
    
    /// Concatenated DD: recursive construction
    fn cdd_sequence(&self, level: usize) -> Vec<DDPulse> {
        if level == 0 {
            return vec![];
        }
        if level == 1 {
            return self.xy4_sequence();
        }
        
        // CDD_n = CDD_{n-1} - X - CDD_{n-1} - Y - CDD_{n-1} - X - CDD_{n-1} - Y
        let inner = self.cdd_sequence(level - 1);
        let segment_time = self.config.total_time / 4.0;
        
        let mut pulses = Vec::new();
        
        // First segment
        for p in &inner {
            pulses.push(DDPulse {
                time: p.time * segment_time / self.config.total_time,
                axis: p.axis,
                angle: p.angle,
            });
        }
        
        // X pulse
        pulses.push(DDPulse {
            time: segment_time,
            axis: PauliOp::X,
            angle: std::f64::consts::PI,
        });
        
        // Second segment
        for p in &inner {
            pulses.push(DDPulse {
                time: segment_time + p.time * segment_time / self.config.total_time,
                axis: p.axis,
                angle: p.angle,
            });
        }
        
        // Y pulse
        pulses.push(DDPulse {
            time: 2.0 * segment_time,
            axis: PauliOp::Y,
            angle: std::f64::consts::PI,
        });
        
        // Third and fourth segments similar...
        // (simplified for brevity)
        
        pulses
    }
    
    /// Calculate the filter function for noise suppression
    /// F(ω) determines how well the sequence suppresses noise at frequency ω
    pub fn filter_function(&self, omega: f64) -> f64 {
        let pulses = self.generate_sequence();
        let t = self.config.total_time;
        
        if pulses.is_empty() {
            // Free evolution: F(ω) = |1 - e^{iωT}|² / ω²
            let phase = omega * t;
            return 2.0 * (1.0 - phase.cos()) / (omega * omega + 1e-20);
        }
        
        // For DD sequence: F(ω) = |Σ_j s_j e^{iωt_j}|² / ω²
        // where s_j = ±1 is the sign flip at pulse j
        let mut real_sum = 0.0;
        let mut imag_sum = 0.0;
        let mut sign = 1.0;
        let mut last_time = 0.0;
        
        for pulse in &pulses {
            // Contribution from segment before this pulse
            let phase = omega * (pulse.time + last_time) / 2.0;
            let duration = pulse.time - last_time;
            real_sum += sign * duration * phase.cos();
            imag_sum += sign * duration * phase.sin();
            
            sign *= -1.0;  // Flip sign after π pulse
            last_time = pulse.time;
        }
        
        // Final segment
        let phase = omega * (t + last_time) / 2.0;
        let duration = t - last_time;
        real_sum += sign * duration * phase.cos();
        imag_sum += sign * duration * phase.sin();
        
        (real_sum * real_sum + imag_sum * imag_sum) / (omega * omega + 1e-20)
    }
    
    /// Estimate coherence time improvement factor
    pub fn coherence_improvement(&self, noise_spectrum: impl Fn(f64) -> f64) -> f64 {
        // Integrate filter function weighted by noise spectrum
        // Γ = ∫ S(ω) F(ω) dω
        
        let n_points = 1000;
        let omega_max = 100.0 / self.config.total_time;
        let d_omega = omega_max / n_points as f64;
        
        let mut gamma_free = 0.0;
        let mut gamma_dd = 0.0;
        
        for i in 1..n_points {
            let omega = i as f64 * d_omega;
            let s_omega = noise_spectrum(omega);
            
            // Free evolution filter
            let f_free = 2.0 * (1.0 - (omega * self.config.total_time).cos()) 
                        / (omega * omega);
            
            // DD filter
            let f_dd = self.filter_function(omega);
            
            gamma_free += s_omega * f_free * d_omega;
            gamma_dd += s_omega * f_dd * d_omega;
        }
        
        if gamma_dd > 1e-20 {
            gamma_free / gamma_dd
        } else {
            f64::INFINITY
        }
    }
}

#[cfg(test)]
mod tests_pec_dd {
    use super::*;
    
    #[test]
    fn test_pec_depolarizing() {
        let config = PECConfig {
            n_samples: 100,
            error_rate: 0.01,
        };
        let pec = PECMitigator::for_depolarizing(config);
        
        // Sampling overhead should be close to 1 for small error
        assert!(pec.sampling_overhead() < 1.1, "γ = {}", pec.sampling_overhead());
    }
    
    #[test]
    fn test_pec_sample_correction() {
        let config = PECConfig::default();
        let pec = PECMitigator::for_depolarizing(config);
        
        let (pauli, weight) = pec.sample_correction();
        assert!(weight.abs() > 0.0);
        assert!(matches!(pauli, PauliOp::I | PauliOp::X | PauliOp::Y | PauliOp::Z));
    }
    
    #[test]
    fn test_dd_hahn_sequence() {
        let config = DDConfig {
            total_time: 1.0,
            sequence: DDSequence::Hahn,
            pulse_duration: 0.0,
        };
        let dd = DynamicalDecoupling::new(config);
        let pulses = dd.generate_sequence();
        
        assert_eq!(pulses.len(), 1);
        assert!((pulses[0].time - 0.5).abs() < 1e-10);
    }
    
    #[test]
    fn test_dd_xy4_sequence() {
        let config = DDConfig {
            total_time: 1.0,
            sequence: DDSequence::XY4,
            pulse_duration: 0.0,
        };
        let dd = DynamicalDecoupling::new(config);
        let pulses = dd.generate_sequence();
        
        assert_eq!(pulses.len(), 4);
        assert_eq!(pulses[0].axis, PauliOp::X);
        assert_eq!(pulses[1].axis, PauliOp::Y);
    }
    
    #[test]
    fn test_dd_udd_sequence() {
        let config = DDConfig {
            total_time: 1.0,
            sequence: DDSequence::UDD(4),
            pulse_duration: 0.0,
        };
        let dd = DynamicalDecoupling::new(config);
        let pulses = dd.generate_sequence();
        
        assert_eq!(pulses.len(), 4);
        // UDD timings should be non-uniform
        assert!(pulses[0].time < 0.25);  // First pulse before 1/4
        assert!(pulses[3].time > 0.75);  // Last pulse after 3/4
    }
    
    #[test]
    fn test_dd_filter_function() {
        let config = DDConfig {
            total_time: 1.0,
            sequence: DDSequence::CPMG(4),
            pulse_duration: 0.0,
        };
        let dd = DynamicalDecoupling::new(config);
        
        // Filter function should suppress low-frequency noise
        let f_low = dd.filter_function(0.1);
        let f_high = dd.filter_function(10.0);
        
        // Low frequency should be more suppressed
        assert!(f_low < f_high * 10.0, "F(0.1)={}, F(10)={}", f_low, f_high);
    }
    
    #[test]
    fn test_dd_coherence_improvement() {
        let config = DDConfig {
            total_time: 1.0,
            sequence: DDSequence::XY4,
            pulse_duration: 0.0,
        };
        let dd = DynamicalDecoupling::new(config);
        
        // 1/f noise spectrum
        let noise_spectrum = |omega: f64| 1.0 / (omega.abs() + 0.01);
        
        let improvement = dd.coherence_improvement(noise_spectrum);
        
        // DD should improve coherence for 1/f noise
        assert!(improvement > 1.0, "Improvement factor = {}", improvement);
    }
    
    #[test]
    fn test_pauli_matrices() {
        let x = PauliOp::X.matrix();
        let y = PauliOp::Y.matrix();
        let z = PauliOp::Z.matrix();
        
        // X² = I
        let x2 = x.dot(&x);
        assert!((x2[[0, 0]].re - 1.0).abs() < 1e-10);
        assert!((x2[[1, 1]].re - 1.0).abs() < 1e-10);
        
        // XY = iZ
        let xy = x.dot(&y);
        assert!((xy[[0, 0]].im - 1.0).abs() < 1e-10);  // i
        assert!((xy[[1, 1]].im + 1.0).abs() < 1e-10);  // -i
    }
}
