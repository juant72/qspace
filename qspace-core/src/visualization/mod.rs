//! Quantum Space Visualization
//!
//! Tools for visualizing quantum states, entanglement, and evolution.

pub mod export;

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Bloch sphere representation of a single qubit
#[derive(Clone, Debug)]
pub struct BlochVector {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl BlochVector {
    /// Create Bloch vector from qubit state |ψ⟩ = α|0⟩ + β|1⟩
    pub fn from_state(state: &Array1<Complex64>) -> Self {
        assert!(state.len() >= 2, "Need at least 2 amplitudes for qubit");
        
        let alpha = state[0];
        let beta = state[1];
        
        // Bloch sphere coordinates:
        // x = 2 Re(α* β)
        // y = 2 Im(α* β)
        // z = |α|² - |β|²
        
        let x = 2.0 * (alpha.conj() * beta).re;
        let y = 2.0 * (alpha.conj() * beta).im;
        let z = alpha.norm_sqr() - beta.norm_sqr();
        
        Self { x, y, z }
    }

    /// Get spherical coordinates (θ, φ)
    pub fn spherical(&self) -> (f64, f64) {
        let r = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if r < 1e-10 {
            return (0.0, 0.0);
        }
        
        let theta = (self.z / r).acos();
        let phi = self.y.atan2(self.x);
        
        (theta, phi)
    }

    /// Check if state is pure (on surface of Bloch sphere)
    pub fn is_pure(&self) -> bool {
        let r = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        (r - 1.0).abs() < 0.01
    }
}

/// Wigner function for continuous variable states
#[derive(Clone, Debug)]
pub struct WignerFunction {
    /// Grid values W(x, p)
    pub values: Array2<f64>,
    /// X (position) range
    pub x_range: (f64, f64),
    /// P (momentum) range
    pub p_range: (f64, f64),
    /// Grid resolution
    pub resolution: usize,
}

impl WignerFunction {
    /// Compute Wigner function for a Fock state representation
    pub fn from_fock_state(state: &Array1<Complex64>, x_range: (f64, f64), p_range: (f64, f64), resolution: usize) -> Self {
        let mut values = Array2::zeros((resolution, resolution));
        
        let dx = (x_range.1 - x_range.0) / resolution as f64;
        let dp = (p_range.1 - p_range.0) / resolution as f64;
        
        for i in 0..resolution {
            let x = x_range.0 + (i as f64 + 0.5) * dx;
            for j in 0..resolution {
                let p = p_range.0 + (j as f64 + 0.5) * dp;
                values[[i, j]] = Self::wigner_point(state, x, p);
            }
        }
        
        Self {
            values,
            x_range,
            p_range,
            resolution,
        }
    }

    fn wigner_point(state: &Array1<Complex64>, x: f64, p: f64) -> f64 {
        // Simplified Wigner function for coherent-like states
        // W(x,p) = (1/π) exp(-x² - p²) for vacuum
        let n_max = state.len();
        
        // Compute using Fock state expansion
        let alpha = Complex64::new(x, p) / 2.0_f64.sqrt();
        let mut w = 0.0;
        
        for n in 0..n_max {
            let psi_n = state[n];
            if psi_n.norm() < 1e-15 { continue; }
            
            // Contribution from |n⟩
            let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
            let laguerre = Self::laguerre_polynomial(n, 2.0 * alpha.norm_sqr());
            w += sign * psi_n.norm_sqr() * laguerre * (-alpha.norm_sqr()).exp();
        }
        
        w / PI
    }

    fn laguerre_polynomial(n: usize, x: f64) -> f64 {
        // L_n(x) using recurrence relation
        if n == 0 { return 1.0; }
        if n == 1 { return 1.0 - x; }
        
        let mut l_prev = 1.0;
        let mut l_curr = 1.0 - x;
        
        for k in 2..=n {
            let l_next = ((2 * k - 1) as f64 - x) * l_curr / k as f64 
                       - (k - 1) as f64 * l_prev / k as f64;
            l_prev = l_curr;
            l_curr = l_next;
        }
        
        l_curr
    }

    /// Get minimum and maximum values
    pub fn range(&self) -> (f64, f64) {
        let min = self.values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        (min, max)
    }

    /// Check for negativity (non-classical signature)
    pub fn has_negativity(&self) -> bool {
        self.values.iter().any(|&v| v < -1e-10)
    }
}

/// Entanglement visualization
#[derive(Clone, Debug)]
pub struct EntanglementMap {
    /// Pairwise entanglement (mutual information or concurrence)
    pub pairwise: Array2<f64>,
    /// Number of subsystems
    pub n_subsystems: usize,
    /// Entanglement measure used
    pub measure: EntanglementMeasure,
}

#[derive(Clone, Copy, Debug)]
pub enum EntanglementMeasure {
    VonNeumannEntropy,
    MutualInformation,
    Concurrence,
    Negativity,
}

impl EntanglementMap {
    /// Compute entanglement map from density matrix
    pub fn from_density_matrix(rho: &Array2<Complex64>, subsystem_dims: &[usize], measure: EntanglementMeasure) -> Self {
        let n = subsystem_dims.len();
        let mut pairwise = Array2::zeros((n, n));
        
        for i in 0..n {
            for j in i+1..n {
                let ent = Self::compute_pairwise_entanglement(rho, subsystem_dims, i, j, measure);
                pairwise[[i, j]] = ent;
                pairwise[[j, i]] = ent;
            }
        }
        
        Self {
            pairwise,
            n_subsystems: n,
            measure,
        }
    }

    fn compute_pairwise_entanglement(
        rho: &Array2<Complex64>,
        dims: &[usize],
        i: usize,
        j: usize,
        measure: EntanglementMeasure,
    ) -> f64 {
        // Simplified: compute von Neumann entropy of reduced state
        let dim_i = dims[i];
        let total_dim: usize = dims.iter().product();
        
        // Trace out all except subsystem i
        let rho_i = Self::partial_trace(rho, dims, i);
        
        match measure {
            EntanglementMeasure::VonNeumannEntropy => {
                Self::von_neumann_entropy(&rho_i)
            }
            _ => {
                // Default to von Neumann for now
                Self::von_neumann_entropy(&rho_i)
            }
        }
    }

    fn partial_trace(rho: &Array2<Complex64>, dims: &[usize], keep: usize) -> Array2<Complex64> {
        let d_keep = dims[keep];
        let mut rho_reduced = Array2::zeros((d_keep, d_keep));
        
        // Simplified partial trace for 2-qubit case
        if dims.len() == 2 && dims[0] == 2 && dims[1] == 2 {
            if keep == 0 {
                // Trace out second qubit
                rho_reduced[[0, 0]] = rho[[0, 0]] + rho[[1, 1]];
                rho_reduced[[0, 1]] = rho[[0, 2]] + rho[[1, 3]];
                rho_reduced[[1, 0]] = rho[[2, 0]] + rho[[3, 1]];
                rho_reduced[[1, 1]] = rho[[2, 2]] + rho[[3, 3]];
            } else {
                // Trace out first qubit
                rho_reduced[[0, 0]] = rho[[0, 0]] + rho[[2, 2]];
                rho_reduced[[0, 1]] = rho[[0, 1]] + rho[[2, 3]];
                rho_reduced[[1, 0]] = rho[[1, 0]] + rho[[3, 2]];
                rho_reduced[[1, 1]] = rho[[1, 1]] + rho[[3, 3]];
            }
        } else {
            // For general case, return maximally mixed
            for i in 0..d_keep {
                rho_reduced[[i, i]] = Complex64::new(1.0 / d_keep as f64, 0.0);
            }
        }
        
        rho_reduced
    }

    fn von_neumann_entropy(rho: &Array2<Complex64>) -> f64 {
        let n = rho.nrows();
        
        // For 2x2, compute eigenvalues analytically
        if n == 2 {
            let a = rho[[0, 0]].re;
            let d = rho[[1, 1]].re;
            let bc = rho[[0, 1]].norm_sqr();
            
            let trace = a + d;
            let det = a * d - bc;
            let disc = (trace * trace - 4.0 * det).max(0.0).sqrt();
            
            let lambda1 = ((trace + disc) / 2.0).max(1e-15);
            let lambda2 = ((trace - disc) / 2.0).max(1e-15);
            
            let s1 = if lambda1 > 1e-15 { -lambda1 * lambda1.ln() } else { 0.0 };
            let s2 = if lambda2 > 1e-15 { -lambda2 * lambda2.ln() } else { 0.0 };
            
            return (s1 + s2) / 2.0_f64.ln(); // Normalize to bits
        }
        
        // For larger matrices, use trace approximation
        let mut entropy = 0.0;
        for i in 0..n {
            let p = rho[[i, i]].re.max(1e-15);
            entropy -= p * p.ln();
        }
        entropy / 2.0_f64.ln()
    }

    /// Get maximum entanglement in the system
    pub fn max_entanglement(&self) -> f64 {
        self.pairwise.iter().cloned().fold(0.0_f64, f64::max)
    }

    /// Get total entanglement (sum of pairwise)
    pub fn total_entanglement(&self) -> f64 {
        let mut total = 0.0;
        for i in 0..self.n_subsystems {
            for j in i+1..self.n_subsystems {
                total += self.pairwise[[i, j]];
            }
        }
        total
    }
}

/// State evolution trajectory
#[derive(Clone, Debug)]
pub struct EvolutionTrajectory {
    /// Time points
    pub times: Vec<f64>,
    /// Expectation values of observables
    pub observables: Vec<Vec<f64>>,
    /// Observable names
    pub observable_names: Vec<String>,
    /// Purity over time
    pub purity: Vec<f64>,
    /// Energy over time (if available)
    pub energy: Option<Vec<f64>>,
}

impl EvolutionTrajectory {
    pub fn new() -> Self {
        Self {
            times: Vec::new(),
            observables: Vec::new(),
            observable_names: Vec::new(),
            purity: Vec::new(),
            energy: None,
        }
    }

    /// Add a time point
    pub fn add_point(&mut self, t: f64, obs_values: Vec<f64>, purity: f64) {
        self.times.push(t);
        
        if self.observables.is_empty() {
            self.observables = vec![Vec::new(); obs_values.len()];
        }
        
        for (i, val) in obs_values.into_iter().enumerate() {
            if i < self.observables.len() {
                self.observables[i].push(val);
            }
        }
        
        self.purity.push(purity);
    }

    /// Get time range
    pub fn time_range(&self) -> (f64, f64) {
        let min = self.times.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        (min, max)
    }
}

/// ASCII visualization for terminal output
pub struct ASCIIVisualizer;

impl ASCIIVisualizer {
    /// Render Bloch vector as ASCII
    pub fn bloch_ascii(bloch: &BlochVector) -> String {
        let (theta, phi) = bloch.spherical();
        let pure = if bloch.is_pure() { "pure" } else { "mixed" };
        
        format!(
            "Bloch Vector ({}):\n  x = {:.3}\n  y = {:.3}\n  z = {:.3}\n  θ = {:.2}°\n  φ = {:.2}°",
            pure,
            bloch.x, bloch.y, bloch.z,
            theta * 180.0 / PI,
            phi * 180.0 / PI
        )
    }

    /// Render Wigner function as ASCII heatmap
    pub fn wigner_ascii(wigner: &WignerFunction, width: usize, height: usize) -> String {
        let chars = [' ', '░', '▒', '▓', '█'];
        let neg_chars = ['·', ':', '+', '*', '#'];
        
        let (min, max) = wigner.range();
        let scale = (max - min).max(1e-10);
        
        let step_x = wigner.resolution / width;
        let step_y = wigner.resolution / height;
        
        let mut result = String::new();
        result.push_str(&format!("Wigner Function ({}x{}):\n", width, height));
        
        for j in (0..height).rev() {
            for i in 0..width {
                let mut sum = 0.0;
                let mut count = 0;
                
                for di in 0..step_x {
                    for dj in 0..step_y {
                        let xi = (i * step_x + di).min(wigner.resolution - 1);
                        let yj = (j * step_y + dj).min(wigner.resolution - 1);
                        sum += wigner.values[[xi, yj]];
                        count += 1;
                    }
                }
                
                let val = sum / count as f64;
                let normalized = ((val - min) / scale * 4.0) as usize;
                
                if val < 0.0 {
                    let idx = ((-val / min.abs()) * 4.0) as usize;
                    result.push(neg_chars[idx.min(4)]);
                } else {
                    result.push(chars[normalized.min(4)]);
                }
            }
            result.push('\n');
        }
        
        if wigner.has_negativity() {
            result.push_str("(Contains negativity - non-classical state)\n");
        }
        
        result
    }

    /// Render entanglement map as ASCII
    pub fn entanglement_ascii(emap: &EntanglementMap) -> String {
        let n = emap.n_subsystems;
        let mut result = String::new();
        
        result.push_str("Entanglement Map:\n");
        result.push_str("    ");
        for j in 0..n {
            result.push_str(&format!(" {:2} ", j));
        }
        result.push('\n');
        
        for i in 0..n {
            result.push_str(&format!("{:2}: ", i));
            for j in 0..n {
                if i == j {
                    result.push_str("  - ");
                } else {
                    let val = emap.pairwise[[i, j]];
                    if val < 0.01 {
                        result.push_str("  . ");
                    } else if val < 0.5 {
                        result.push_str(&format!("{:.1} ", val));
                    } else {
                        result.push_str(&format!("{:.1}*", val));
                    }
                }
            }
            result.push('\n');
        }
        
        result.push_str(&format!("\nMax entanglement: {:.3}\n", emap.max_entanglement()));
        result.push_str(&format!("Total entanglement: {:.3}\n", emap.total_entanglement()));
        
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bloch_vector_zero() {
        let state = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let bloch = BlochVector::from_state(&state);
        
        assert!((bloch.z - 1.0).abs() < 1e-10, "z = {}", bloch.z);
        assert!(bloch.x.abs() < 1e-10);
        assert!(bloch.y.abs() < 1e-10);
    }

    #[test]
    fn test_bloch_vector_one() {
        let state = Array1::from_vec(vec![
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0, 0.0),
        ]);
        
        let bloch = BlochVector::from_state(&state);
        
        assert!((bloch.z + 1.0).abs() < 1e-10, "z = {}", bloch.z);
    }

    #[test]
    fn test_bloch_vector_plus() {
        let state = Array1::from_vec(vec![
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        ]);
        
        let bloch = BlochVector::from_state(&state);
        
        assert!((bloch.x - 1.0).abs() < 1e-10, "x = {}", bloch.x);
        assert!(bloch.z.abs() < 1e-10);
    }

    #[test]
    fn test_bloch_is_pure() {
        let state = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let bloch = BlochVector::from_state(&state);
        assert!(bloch.is_pure());
    }

    #[test]
    fn test_wigner_vacuum() {
        let vacuum = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let wigner = WignerFunction::from_fock_state(&vacuum, (-3.0, 3.0), (-3.0, 3.0), 20);
        
        // Vacuum Wigner should be positive (Gaussian)
        assert!(!wigner.has_negativity(), "Vacuum should not have negativity");
    }

    #[test]
    fn test_entanglement_map_product() {
        // Product state |00⟩
        let mut rho = Array2::zeros((4, 4));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let emap = EntanglementMap::from_density_matrix(&rho, &[2, 2], EntanglementMeasure::VonNeumannEntropy);
        
        // Product state should have low entanglement
        assert!(emap.max_entanglement() < 0.1, "Product state entanglement = {}", emap.max_entanglement());
    }

    #[test]
    fn test_ascii_bloch() {
        let state = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        
        let bloch = BlochVector::from_state(&state);
        let ascii = ASCIIVisualizer::bloch_ascii(&bloch);
        
        assert!(ascii.contains("Bloch Vector"));
        assert!(ascii.contains("z ="));
    }

    #[test]
    fn test_evolution_trajectory() {
        let mut traj = EvolutionTrajectory::new();
        traj.observable_names = vec!["<X>".to_string(), "<Z>".to_string()];
        
        traj.add_point(0.0, vec![0.0, 1.0], 1.0);
        traj.add_point(0.1, vec![0.1, 0.9], 0.99);
        
        assert_eq!(traj.times.len(), 2);
        assert_eq!(traj.time_range(), (0.0, 0.1));
    }
}
