//! Adaptive Time Stepping for Quantum Evolution
//!
//! Implements error-controlled time stepping for Schrödinger and Lindblad evolution.
//! Uses embedded Runge-Kutta methods with automatic step size adjustment.

use ndarray::Array2;
use num_complex::Complex64;
use crate::error::{Error, Result};

/// Configuration for adaptive time stepping
#[derive(Clone, Debug)]
pub struct AdaptiveConfig {
    /// Absolute tolerance
    pub atol: f64,
    /// Relative tolerance
    pub rtol: f64,
    /// Minimum allowed step size
    pub dt_min: f64,
    /// Maximum allowed step size
    pub dt_max: f64,
    /// Safety factor for step size adjustment
    pub safety: f64,
    /// Maximum step size increase factor
    pub max_factor: f64,
    /// Minimum step size decrease factor
    pub min_factor: f64,
}

impl Default for AdaptiveConfig {
    fn default() -> Self {
        Self {
            atol: 1e-8,
            rtol: 1e-6,
            dt_min: 1e-15,
            dt_max: 1.0,
            safety: 0.9,
            max_factor: 5.0,
            min_factor: 0.2,
        }
    }
}

/// Result of adaptive evolution
#[derive(Clone, Debug)]
pub struct AdaptiveResult {
    /// Final time reached
    pub t_final: f64,
    /// Number of accepted steps
    pub accepted_steps: usize,
    /// Number of rejected steps
    pub rejected_steps: usize,
    /// Final step size used
    pub final_dt: f64,
    /// Maximum error encountered
    pub max_error: f64,
    /// Total accumulated error estimate
    pub total_error: f64,
}

/// Adaptive time stepper using RK45 (Dormand-Prince)
pub struct AdaptiveEvolver {
    config: AdaptiveConfig,
}

impl AdaptiveEvolver {
    pub fn new(config: AdaptiveConfig) -> Self {
        Self { config }
    }

    pub fn with_default() -> Self {
        Self::new(AdaptiveConfig::default())
    }

    /// Evolve state from t=0 to t=t_final with error control
    pub fn evolve<F>(
        &self,
        state: &mut Array2<Complex64>,
        derivative: F,
        t_final: f64,
    ) -> Result<AdaptiveResult>
    where
        F: Fn(f64, &Array2<Complex64>) -> Array2<Complex64>,
    {
        let mut t = 0.0;
        let mut dt = (t_final / 100.0).min(self.config.dt_max).max(self.config.dt_min);
        
        let mut accepted = 0;
        let mut rejected = 0;
        let mut max_error = 0.0_f64;
        let mut total_error = 0.0;

        while t < t_final {
            // Don't overshoot
            if t + dt > t_final {
                dt = t_final - t;
            }

            // RK45 step (Dormand-Prince)
            let (y_new, y_err, error) = self.rk45_step(state, &derivative, t, dt);

            if error <= 1.0 {
                // Accept step
                *state = y_new;
                t += dt;
                accepted += 1;
                max_error = max_error.max(error * self.combined_tolerance(state));
                total_error += error * self.combined_tolerance(state);

                // Increase step size
                let factor = self.config.safety * error.powf(-0.2);
                let factor = factor.min(self.config.max_factor).max(1.0);
                dt = (dt * factor).min(self.config.dt_max);
            } else {
                // Reject step
                rejected += 1;

                // Decrease step size
                let factor = self.config.safety * error.powf(-0.25);
                let factor = factor.max(self.config.min_factor);
                dt = (dt * factor).max(self.config.dt_min);

                if dt <= self.config.dt_min {
                    return Err(Error::InvalidConfiguration(
                        format!("Step size {} below minimum {}", dt, self.config.dt_min)
                    ));
                }
            }
        }

        Ok(AdaptiveResult {
            t_final: t,
            accepted_steps: accepted,
            rejected_steps: rejected,
            final_dt: dt,
            max_error,
            total_error,
        })
    }

    /// Single RK45 step with error estimate
    fn rk45_step<F>(
        &self,
        y: &Array2<Complex64>,
        f: &F,
        t: f64,
        dt: f64,
    ) -> (Array2<Complex64>, Array2<Complex64>, f64)
    where
        F: Fn(f64, &Array2<Complex64>) -> Array2<Complex64>,
    {
        // Dormand-Prince coefficients
        let a21 = 1.0 / 5.0;
        let a31 = 3.0 / 40.0;
        let a32 = 9.0 / 40.0;
        let a41 = 44.0 / 45.0;
        let a42 = -56.0 / 15.0;
        let a43 = 32.0 / 9.0;
        let a51 = 19372.0 / 6561.0;
        let a52 = -25360.0 / 2187.0;
        let a53 = 64448.0 / 6561.0;
        let a54 = -212.0 / 729.0;
        let a61 = 9017.0 / 3168.0;
        let a62 = -355.0 / 33.0;
        let a63 = 46732.0 / 5247.0;
        let a64 = 49.0 / 176.0;
        let a65 = -5103.0 / 18656.0;

        // 5th order weights
        let b1 = 35.0 / 384.0;
        let b3 = 500.0 / 1113.0;
        let b4 = 125.0 / 192.0;
        let b5 = -2187.0 / 6784.0;
        let b6 = 11.0 / 84.0;

        // 4th order weights (for error estimate)
        let b1s = 5179.0 / 57600.0;
        let b3s = 7571.0 / 16695.0;
        let b4s = 393.0 / 640.0;
        let b5s = -92097.0 / 339200.0;
        let b6s = 187.0 / 2100.0;
        let b7s = 1.0 / 40.0;

        // Compute stages
        let k1 = f(t, y);
        
        let y2 = y + &(&k1 * Complex64::new(dt * a21, 0.0));
        let k2 = f(t + dt / 5.0, &y2);
        
        let y3 = y + &(&k1 * Complex64::new(dt * a31, 0.0)) 
                   + &(&k2 * Complex64::new(dt * a32, 0.0));
        let k3 = f(t + 3.0 * dt / 10.0, &y3);
        
        let y4 = y + &(&k1 * Complex64::new(dt * a41, 0.0))
                   + &(&k2 * Complex64::new(dt * a42, 0.0))
                   + &(&k3 * Complex64::new(dt * a43, 0.0));
        let k4 = f(t + 4.0 * dt / 5.0, &y4);
        
        let y5 = y + &(&k1 * Complex64::new(dt * a51, 0.0))
                   + &(&k2 * Complex64::new(dt * a52, 0.0))
                   + &(&k3 * Complex64::new(dt * a53, 0.0))
                   + &(&k4 * Complex64::new(dt * a54, 0.0));
        let k5 = f(t + 8.0 * dt / 9.0, &y5);
        
        let y6 = y + &(&k1 * Complex64::new(dt * a61, 0.0))
                   + &(&k2 * Complex64::new(dt * a62, 0.0))
                   + &(&k3 * Complex64::new(dt * a63, 0.0))
                   + &(&k4 * Complex64::new(dt * a64, 0.0))
                   + &(&k5 * Complex64::new(dt * a65, 0.0));
        let k6 = f(t + dt, &y6);

        // 5th order solution
        let y_new = y + &(&k1 * Complex64::new(dt * b1, 0.0))
                     + &(&k3 * Complex64::new(dt * b3, 0.0))
                     + &(&k4 * Complex64::new(dt * b4, 0.0))
                     + &(&k5 * Complex64::new(dt * b5, 0.0))
                     + &(&k6 * Complex64::new(dt * b6, 0.0));

        // 4th order solution for error estimate
        let k7 = f(t + dt, &y_new);
        let y_err = &(&k1 * Complex64::new(dt * (b1 - b1s), 0.0))
                  + &(&k3 * Complex64::new(dt * (b3 - b3s), 0.0))
                  + &(&k4 * Complex64::new(dt * (b4 - b4s), 0.0))
                  + &(&k5 * Complex64::new(dt * (b5 - b5s), 0.0))
                  + &(&k6 * Complex64::new(dt * (b6 - b6s), 0.0))
                  + &(&k7 * Complex64::new(dt * (-b7s), 0.0));

        // Compute error norm
        let error = self.error_norm(&y_err, &y_new);

        (y_new, y_err, error)
    }

    /// Compute scaled error norm
    fn error_norm(&self, err: &Array2<Complex64>, y: &Array2<Complex64>) -> f64 {
        let mut max_err = 0.0_f64;
        
        for (e, yi) in err.iter().zip(y.iter()) {
            let scale = self.config.atol + self.config.rtol * yi.norm();
            let scaled = e.norm() / scale;
            max_err = max_err.max(scaled);
        }
        
        max_err
    }

    /// Combined tolerance for a state
    fn combined_tolerance(&self, y: &Array2<Complex64>) -> f64 {
        let norm: f64 = y.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        self.config.atol + self.config.rtol * norm
    }
}

/// Convenience function for Schrödinger evolution with adaptive stepping
pub fn evolve_schrodinger_adaptive(
    state: &mut Array2<Complex64>,
    hamiltonian: &Array2<Complex64>,
    t_final: f64,
    config: Option<AdaptiveConfig>,
) -> Result<AdaptiveResult> {
    let evolver = AdaptiveEvolver::new(config.unwrap_or_default());
    
    let h = hamiltonian.clone();
    let derivative = move |_t: f64, psi: &Array2<Complex64>| {
        // dψ/dt = -i H ψ
        let mut result = h.dot(psi);
        result.mapv_inplace(|x| x * Complex64::new(0.0, -1.0));
        result
    };
    
    evolver.evolve(state, derivative, t_final)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_adaptive_config_default() {
        let config = AdaptiveConfig::default();
        assert!(config.atol > 0.0);
        assert!(config.rtol > 0.0);
        assert!(config.dt_min < config.dt_max);
    }

    #[test]
    fn test_simple_evolution() {
        let evolver = AdaptiveEvolver::with_default();
        
        // Simple exponential decay: dy/dt = -y
        let mut y = Array2::from_elem((2, 2), Complex64::new(1.0, 0.0));
        
        let derivative = |_t: f64, state: &Array2<Complex64>| {
            state.mapv(|x| x * Complex64::new(-1.0, 0.0))
        };
        
        let result = evolver.evolve(&mut y, derivative, 1.0).unwrap();
        
        // y(1) = e^(-1) ≈ 0.368
        let expected = (-1.0_f64).exp();
        let actual = y[[0, 0]].re;
        
        assert!((actual - expected).abs() < 0.01, 
                "Expected {}, got {}", expected, actual);
        assert!(result.accepted_steps > 0);
    }

    #[test]
    fn test_oscillatory_evolution() {
        let evolver = AdaptiveEvolver::with_default();
        
        // Harmonic oscillator: dy/dt = i*ω*y
        let omega = 2.0 * std::f64::consts::PI;
        let mut y = Array2::from_elem((1, 1), Complex64::new(1.0, 0.0));
        
        let derivative = move |_t: f64, state: &Array2<Complex64>| {
            state.mapv(|x| x * Complex64::new(0.0, omega))
        };
        
        // Evolve for one period
        let result = evolver.evolve(&mut y, derivative, 1.0).unwrap();
        
        // Should return to initial state
        let final_val = y[[0, 0]];
        assert!((final_val.re - 1.0).abs() < 0.01, 
                "Real part: {}", final_val.re);
        assert!(final_val.im.abs() < 0.01, 
                "Imag part: {}", final_val.im);
        assert!(result.rejected_steps < result.accepted_steps);
    }

    #[test]
    fn test_error_control() {
        // Tight tolerance should give more steps
        let tight = AdaptiveConfig {
            atol: 1e-12,
            rtol: 1e-10,
            ..Default::default()
        };
        
        let loose = AdaptiveConfig {
            atol: 1e-4,
            rtol: 1e-3,
            ..Default::default()
        };
        
        let derivative = |_t: f64, state: &Array2<Complex64>| {
            state.mapv(|x| x * Complex64::new(-1.0, 0.0))
        };
        
        let mut y1 = Array2::from_elem((1, 1), Complex64::new(1.0, 0.0));
        let mut y2 = y1.clone();
        
        let r1 = AdaptiveEvolver::new(tight).evolve(&mut y1, derivative, 1.0).unwrap();
        let r2 = AdaptiveEvolver::new(loose).evolve(&mut y2, derivative, 1.0).unwrap();
        
        assert!(r1.accepted_steps >= r2.accepted_steps,
                "Tight: {} steps, Loose: {} steps", 
                r1.accepted_steps, r2.accepted_steps);
    }
}
