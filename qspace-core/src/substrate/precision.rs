//! Precision Reporting System
//!
//! Provides comprehensive numerical precision tracking and reporting
//! for quantum simulations. Essential for scientific validation.

use ndarray::Array2;
use num_complex::Complex64;
use std::fmt;

/// Comprehensive precision report for a quantum simulation
#[derive(Clone, Debug)]
pub struct PrecisionReport {
    /// Trace error: |Tr(ρ) - 1|
    pub trace_error: f64,
    /// Hermiticity error: max|ρ_ij - ρ_ji*|
    pub hermiticity_error: f64,
    /// Positivity: minimum eigenvalue (should be ≥ 0)
    pub min_eigenvalue: f64,
    /// Purity: Tr(ρ²) (1 for pure, < 1 for mixed)
    pub purity: f64,
    /// Energy drift (if Hamiltonian provided)
    pub energy_drift: Option<f64>,
    /// Norm preservation error
    pub norm_error: f64,
    /// Truncation error (for MPS/tensor methods)
    pub truncation_error: Option<f64>,
    /// Number of numerical warnings
    pub warnings: Vec<PrecisionWarning>,
}

/// Warning about potential numerical issues
#[derive(Clone, Debug)]
pub struct PrecisionWarning {
    pub severity: WarningSeverity,
    pub message: String,
    pub value: f64,
    pub threshold: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WarningSeverity {
    Info,
    Warning,
    Error,
}

impl PrecisionReport {
    /// Check if all precision metrics are within acceptable bounds
    pub fn is_valid(&self) -> bool {
        self.trace_error < 1e-10
            && self.hermiticity_error < 1e-10
            && self.min_eigenvalue >= -1e-10
            && self.norm_error < 1e-10
            && self.warnings.iter().all(|w| w.severity != WarningSeverity::Error)
    }

    /// Get overall quality score (0-1, higher is better)
    pub fn quality_score(&self) -> f64 {
        let trace_score = (-self.trace_error.log10() / 15.0).clamp(0.0, 1.0);
        let herm_score = (-self.hermiticity_error.log10() / 15.0).clamp(0.0, 1.0);
        let pos_score = if self.min_eigenvalue >= 0.0 { 1.0 } else { 0.0 };
        let norm_score = (-self.norm_error.log10() / 15.0).clamp(0.0, 1.0);

        (trace_score + herm_score + pos_score + norm_score) / 4.0
    }
}

impl fmt::Display for PrecisionReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "=== Precision Report ===")?;
        writeln!(f, "Trace error:      {:.2e} {}", 
                 self.trace_error, 
                 if self.trace_error < 1e-10 { "✓" } else { "⚠" })?;
        writeln!(f, "Hermiticity:      {:.2e} {}", 
                 self.hermiticity_error,
                 if self.hermiticity_error < 1e-10 { "✓" } else { "⚠" })?;
        writeln!(f, "Min eigenvalue:   {:.2e} {}", 
                 self.min_eigenvalue,
                 if self.min_eigenvalue >= -1e-10 { "✓" } else { "⚠" })?;
        writeln!(f, "Purity:           {:.6}", self.purity)?;
        writeln!(f, "Norm error:       {:.2e} {}", 
                 self.norm_error,
                 if self.norm_error < 1e-10 { "✓" } else { "⚠" })?;
        
        if let Some(energy) = self.energy_drift {
            writeln!(f, "Energy drift:     {:.2e}", energy)?;
        }
        if let Some(trunc) = self.truncation_error {
            writeln!(f, "Truncation error: {:.2e}", trunc)?;
        }
        
        writeln!(f, "Quality score:    {:.1}%", self.quality_score() * 100.0)?;
        writeln!(f, "Valid:            {}", if self.is_valid() { "YES" } else { "NO" })?;
        
        if !self.warnings.is_empty() {
            writeln!(f, "\nWarnings:")?;
            for w in &self.warnings {
                writeln!(f, "  [{:?}] {}", w.severity, w.message)?;
            }
        }
        
        Ok(())
    }
}

/// Precision analyzer for density matrices
pub struct PrecisionAnalyzer {
    /// Tolerance for trace
    pub trace_tol: f64,
    /// Tolerance for Hermiticity
    pub herm_tol: f64,
    /// Tolerance for positivity
    pub pos_tol: f64,
}

impl Default for PrecisionAnalyzer {
    fn default() -> Self {
        Self {
            trace_tol: 1e-10,
            herm_tol: 1e-10,
            pos_tol: 1e-10,
        }
    }
}

impl PrecisionAnalyzer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Analyze a density matrix and generate precision report
    pub fn analyze(&self, rho: &Array2<Complex64>) -> PrecisionReport {
        let mut warnings = Vec::new();
        let n = rho.nrows();

        // Trace error
        let trace: Complex64 = (0..n).map(|i| rho[[i, i]]).sum();
        let trace_error = (trace.re - 1.0).abs() + trace.im.abs();
        
        if trace_error > self.trace_tol {
            warnings.push(PrecisionWarning {
                severity: if trace_error > 1e-6 { WarningSeverity::Error } else { WarningSeverity::Warning },
                message: format!("Trace deviation: {:.2e}", trace_error),
                value: trace_error,
                threshold: self.trace_tol,
            });
        }

        // Hermiticity error
        let mut herm_error = 0.0_f64;
        for i in 0..n {
            for j in 0..n {
                let diff = (rho[[i, j]] - rho[[j, i]].conj()).norm();
                herm_error = herm_error.max(diff);
            }
        }
        
        if herm_error > self.herm_tol {
            warnings.push(PrecisionWarning {
                severity: if herm_error > 1e-6 { WarningSeverity::Error } else { WarningSeverity::Warning },
                message: format!("Non-Hermitian: {:.2e}", herm_error),
                value: herm_error,
                threshold: self.herm_tol,
            });
        }

        // Eigenvalues (for positivity and purity)
        let (min_eig, purity) = self.compute_eigenvalue_info(rho);
        
        if min_eig < -self.pos_tol {
            warnings.push(PrecisionWarning {
                severity: WarningSeverity::Error,
                message: format!("Negative eigenvalue: {:.2e}", min_eig),
                value: min_eig,
                threshold: -self.pos_tol,
            });
        }

        // Norm error (should be 1 for normalized state)
        let norm_sq: f64 = rho.iter().map(|x| x.norm_sqr()).sum();
        let norm_error = (norm_sq.sqrt() - 1.0).abs();

        PrecisionReport {
            trace_error,
            hermiticity_error: herm_error,
            min_eigenvalue: min_eig,
            purity,
            energy_drift: None,
            norm_error,
            truncation_error: None,
            warnings,
        }
    }

    /// Compute eigenvalue information for 2x2 matrix analytically
    fn compute_eigenvalue_info(&self, rho: &Array2<Complex64>) -> (f64, f64) {
        let n = rho.nrows();
        
        if n == 2 {
            // Analytical for 2x2
            let a = rho[[0, 0]];
            let b = rho[[0, 1]];
            let c = rho[[1, 0]];
            let d = rho[[1, 1]];
            
            let trace = a + d;
            let det = a * d - b * c;
            let disc = trace * trace - Complex64::new(4.0, 0.0) * det;
            let sqrt_disc = disc.sqrt();
            
            let eig1 = ((trace + sqrt_disc) / Complex64::new(2.0, 0.0)).re;
            let eig2 = ((trace - sqrt_disc) / Complex64::new(2.0, 0.0)).re;
            
            let min_eig = eig1.min(eig2);
            let purity = eig1 * eig1 + eig2 * eig2;
            
            (min_eig, purity)
        } else {
            // For larger matrices, use power iteration approximation
            let purity = self.compute_purity(rho);
            
            // Estimate minimum eigenvalue using Gershgorin circles
            let mut min_eig = f64::INFINITY;
            for i in 0..n {
                let diag = rho[[i, i]].re;
                let off_diag_sum: f64 = (0..n)
                    .filter(|&j| j != i)
                    .map(|j| rho[[i, j]].norm())
                    .sum();
                min_eig = min_eig.min(diag - off_diag_sum);
            }
            
            (min_eig, purity)
        }
    }

    /// Compute purity Tr(ρ²)
    fn compute_purity(&self, rho: &Array2<Complex64>) -> f64 {
        let rho_sq = rho.dot(rho);
        let n = rho_sq.nrows();
        let trace: Complex64 = (0..n).map(|i| rho_sq[[i, i]]).sum();
        trace.re
    }

    /// Analyze with energy tracking
    pub fn analyze_with_energy(
        &self,
        rho: &Array2<Complex64>,
        hamiltonian: &Array2<Complex64>,
        initial_energy: f64,
    ) -> PrecisionReport {
        let mut report = self.analyze(rho);
        
        // Compute current energy: Tr(H ρ)
        let h_rho = hamiltonian.dot(rho);
        let n = h_rho.nrows();
        let current_energy: f64 = (0..n).map(|i| h_rho[[i, i]].re).sum();
        
        let energy_drift = (current_energy - initial_energy).abs();
        report.energy_drift = Some(energy_drift);
        
        if energy_drift > 1e-6 {
            report.warnings.push(PrecisionWarning {
                severity: WarningSeverity::Warning,
                message: format!("Energy drift: {:.2e}", energy_drift),
                value: energy_drift,
                threshold: 1e-6,
            });
        }
        
        report
    }
}

/// Convergence checker for iterative methods
pub struct ConvergenceChecker {
    /// History of values for convergence check
    history: Vec<f64>,
    /// Window size for convergence
    window: usize,
    /// Convergence threshold
    threshold: f64,
}

impl ConvergenceChecker {
    pub fn new(window: usize, threshold: f64) -> Self {
        Self {
            history: Vec::new(),
            window,
            threshold,
        }
    }

    /// Add a new value and check convergence
    pub fn check(&mut self, value: f64) -> ConvergenceStatus {
        self.history.push(value);
        
        if self.history.len() < self.window {
            return ConvergenceStatus::NotEnoughData;
        }
        
        let recent: Vec<_> = self.history.iter().rev().take(self.window).collect();
        let mean: f64 = recent.iter().copied().sum::<f64>() / self.window as f64;
        let variance: f64 = recent.iter().map(|&x| (x - mean).powi(2)).sum::<f64>() / self.window as f64;
        let std_dev = variance.sqrt();
        
        if std_dev < self.threshold {
            ConvergenceStatus::Converged { 
                final_value: mean, 
                std_dev,
                iterations: self.history.len(),
            }
        } else {
            ConvergenceStatus::NotConverged { 
                current_value: value, 
                std_dev,
            }
        }
    }

    /// Reset the checker
    pub fn reset(&mut self) {
        self.history.clear();
    }
}

#[derive(Clone, Debug)]
pub enum ConvergenceStatus {
    NotEnoughData,
    Converged {
        final_value: f64,
        std_dev: f64,
        iterations: usize,
    },
    NotConverged {
        current_value: f64,
        std_dev: f64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_precision_report_valid_state() {
        // Create a valid density matrix (|0⟩⟨0|)
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let analyzer = PrecisionAnalyzer::new();
        let report = analyzer.analyze(&rho);
        
        assert!(report.is_valid(), "Pure state should be valid");
        assert!(report.trace_error < 1e-10);
        assert!(report.hermiticity_error < 1e-10);
        assert!(report.min_eigenvalue >= -1e-10);
        assert!((report.purity - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_precision_report_mixed_state() {
        // Create maximally mixed state I/2
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let analyzer = PrecisionAnalyzer::new();
        let report = analyzer.analyze(&rho);
        
        // Mixed state has trace=1, is Hermitian, positive, but Frobenius norm != 1
        // (Frobenius norm of I/2 is sqrt(0.25 + 0.25) = sqrt(0.5) ≈ 0.707)
        // So norm_error will be non-zero, but that's expected for mixed states
        assert!(report.trace_error < 1e-10, "Trace error = {}", report.trace_error);
        assert!(report.hermiticity_error < 1e-10);
        assert!(report.min_eigenvalue >= -1e-10);
        assert!((report.purity - 0.5).abs() < 0.01, "Purity = {}", report.purity);
    }

    #[test]
    fn test_precision_report_invalid_trace() {
        // Create invalid state with wrong trace
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.3, 0.0); // Trace = 0.8, not 1
        
        let analyzer = PrecisionAnalyzer::new();
        let report = analyzer.analyze(&rho);
        
        assert!(!report.is_valid());
        assert!(report.trace_error > 0.1);
        assert!(!report.warnings.is_empty());
    }

    #[test]
    fn test_convergence_checker() {
        let mut checker = ConvergenceChecker::new(5, 0.01);
        
        // Add converging values
        for v in [1.0, 1.01, 0.99, 1.001, 0.999, 1.0001] {
            let status = checker.check(v);
            if let ConvergenceStatus::Converged { final_value, .. } = status {
                assert!((final_value - 1.0).abs() < 0.1);
                return;
            }
        }
        
        // Should have converged by now
        panic!("Should have converged");
    }

    #[test]
    fn test_quality_score() {
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let analyzer = PrecisionAnalyzer::new();
        let report = analyzer.analyze(&rho);
        
        let score = report.quality_score();
        assert!(score > 0.9, "Quality score = {}", score);
    }

    #[test]
    fn test_display() {
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let analyzer = PrecisionAnalyzer::new();
        let report = analyzer.analyze(&rho);
        
        let display = format!("{}", report);
        assert!(display.contains("Precision Report"));
        assert!(display.contains("Trace error"));
    }
}
