//! Continuous Variable (CV) View - Gaussian quantum computing paradigm
//!
//! This view interprets the substrate as continuous-variable quantum systems
//! (like optical modes, mechanical oscillators). Operations are Gaussian
//! transformations: displacement, squeezing, rotation, beam splitters.
//!
//! This is the paradigm used by photonic quantum computers (Xanadu, etc.)

use crate::substrate::{QuantumSubstrate, QuantumState, Operator, HilbertSpace, Hamiltonian};
use crate::error::{Error, Result};
use super::traits::QuantumView;
use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Continuous Variable view of the quantum substrate
///
/// This view interprets each subsystem as a bosonic mode (harmonic oscillator)
/// and provides Gaussian operations familiar from quantum optics.
pub struct CVView {
    substrate: QuantumSubstrate,
    num_modes: usize,
    /// Truncation dimension for each mode (Fock space cutoff)
    cutoff: usize,
}

/// Gaussian operations on CV systems
#[derive(Clone, Debug)]
pub enum GaussianOp {
    // Single-mode operations
    /// Displacement: D(α) = exp(α a† - α* a)
    Displacement { alpha: Complex64 },
    /// Squeezing: S(r, φ) = exp(r/2 (e^{-iφ} a² - e^{iφ} a†²))
    Squeezing { r: f64, phi: f64 },
    /// Phase rotation: R(θ) = exp(iθ a†a)
    Rotation { theta: f64 },
    
    // Two-mode operations
    /// Beam splitter: BS(θ, φ) = exp(θ(e^{iφ} a†b - e^{-iφ} ab†))
    BeamSplitter { theta: f64, phi: f64 },
    /// Two-mode squeezing: S2(r, φ) = exp(r(e^{-iφ} ab - e^{iφ} a†b†))
    TwoModeSqueeze { r: f64, phi: f64 },
}

/// CV state types
#[derive(Clone, Debug)]
pub enum CVState {
    /// Vacuum state |0⟩
    Vacuum,
    /// Coherent state |α⟩
    Coherent(Complex64),
    /// Squeezed vacuum S(r)|0⟩
    Squeezed { r: f64, phi: f64 },
    /// Fock state |n⟩
    Fock(usize),
    /// Thermal state with mean photon number n̄
    Thermal(f64),
}

impl CVView {
    /// Create a new CV view with n modes, each truncated at cutoff
    pub fn new(num_modes: usize, cutoff: usize) -> Result<Self> {
        let dims: Vec<usize> = vec![cutoff; num_modes];
        let hilbert = HilbertSpace::new(&dims);
        let dim = hilbert.dimension();
        
        let substrate = QuantumSubstrate::new(hilbert)
            .with_state(QuantumState::vacuum(dim));
        
        Ok(Self {
            substrate,
            num_modes,
            cutoff,
        })
    }
    
    /// Number of modes
    pub fn num_modes(&self) -> usize {
        self.num_modes
    }
    
    /// Fock space cutoff
    pub fn cutoff(&self) -> usize {
        self.cutoff
    }
    
    /// Prepare a mode in a specific CV state
    pub fn prepare(&mut self, mode: usize, state: CVState) -> Result<()> {
        if mode >= self.num_modes {
            return Err(Error::InvalidConfiguration(
                format!("Mode {} out of range", mode)
            ));
        }
        
        let state_vector = match state {
            CVState::Vacuum => self.vacuum_state(),
            CVState::Coherent(alpha) => self.coherent_state(alpha),
            CVState::Squeezed { r, phi } => self.squeezed_state(r, phi),
            CVState::Fock(n) => self.fock_state(n),
            CVState::Thermal(n_bar) => self.thermal_state(n_bar),
        };
        
        // For now, prepare in product state (simplified)
        // Full implementation would handle entangled preparations
        let prep_op = self.preparation_operator(mode, &state_vector);
        self.substrate.apply_operator(&prep_op)?;
        
        Ok(())
    }
    
    /// Apply a Gaussian operation to a single mode
    pub fn apply(&mut self, op: GaussianOp, mode: usize) -> Result<()> {
        if mode >= self.num_modes {
            return Err(Error::InvalidConfiguration(
                format!("Mode {} out of range", mode)
            ));
        }
        
        let op_matrix = match op {
            GaussianOp::Displacement { alpha } => self.displacement_matrix(alpha),
            GaussianOp::Squeezing { r, phi } => self.squeezing_matrix(r, phi),
            GaussianOp::Rotation { theta } => self.rotation_matrix(theta),
            _ => return Err(Error::InvalidConfiguration(
                "Two-mode operation on single mode".into()
            )),
        };
        
        let full_op = self.embed_single_mode_op(&op_matrix, mode);
        self.substrate.apply_operator(&full_op)
    }
    
    /// Apply a two-mode Gaussian operation
    pub fn apply2(&mut self, op: GaussianOp, mode1: usize, mode2: usize) -> Result<()> {
        if mode1 >= self.num_modes || mode2 >= self.num_modes {
            return Err(Error::InvalidConfiguration("Mode out of range".into()));
        }
        
        let op_matrix = match op {
            GaussianOp::BeamSplitter { theta, phi } => self.beam_splitter_matrix(theta, phi),
            GaussianOp::TwoModeSqueeze { r, phi } => self.two_mode_squeeze_matrix(r, phi),
            _ => return Err(Error::InvalidConfiguration(
                "Single-mode operation on two modes".into()
            )),
        };
        
        let full_op = self.embed_two_mode_op(&op_matrix, mode1, mode2);
        self.substrate.apply_operator(&full_op)
    }
    
    /// Get mean photon number ⟨n⟩ = ⟨a†a⟩ for a mode
    pub fn mean_photon_number(&self, mode: usize) -> f64 {
        let n_op = self.number_operator(mode);
        self.substrate.state().expectation(&n_op)
    }
    
    /// Get quadrature expectation ⟨x⟩ where x = (a + a†)/√2
    pub fn mean_x(&self, mode: usize) -> f64 {
        let x_op = self.x_quadrature_operator(mode);
        self.substrate.state().expectation(&x_op)
    }
    
    /// Get quadrature expectation ⟨p⟩ where p = i(a† - a)/√2
    pub fn mean_p(&self, mode: usize) -> f64 {
        let p_op = self.p_quadrature_operator(mode);
        self.substrate.state().expectation(&p_op)
    }
    
    /// Get quadrature variance Var(x)
    pub fn variance_x(&self, mode: usize) -> f64 {
        let x_op = self.x_quadrature_operator(mode);
        let x2_op = x_op.mul(&x_op);
        
        let mean_x = self.substrate.state().expectation(&x_op);
        let mean_x2 = self.substrate.state().expectation(&x2_op);
        
        mean_x2 - mean_x * mean_x
    }
    
    /// Get quadrature variance Var(p)
    pub fn variance_p(&self, mode: usize) -> f64 {
        let p_op = self.p_quadrature_operator(mode);
        let p2_op = p_op.mul(&p_op);
        
        let mean_p = self.substrate.state().expectation(&p_op);
        let mean_p2 = self.substrate.state().expectation(&p2_op);
        
        mean_p2 - mean_p * mean_p
    }
    
    /// Check if state is squeezed (variance below vacuum level 0.5)
    pub fn is_squeezed(&self, mode: usize) -> bool {
        let var_x = self.variance_x(mode);
        let var_p = self.variance_p(mode);
        var_x < 0.5 || var_p < 0.5
    }
    
    // === Internal helper methods ===
    
    fn vacuum_state(&self) -> Array1<Complex64> {
        let mut state = Array1::zeros(self.cutoff);
        state[0] = Complex64::new(1.0, 0.0);
        state
    }
    
    fn fock_state(&self, n: usize) -> Array1<Complex64> {
        let mut state = Array1::zeros(self.cutoff);
        if n < self.cutoff {
            state[n] = Complex64::new(1.0, 0.0);
        }
        state
    }
    
    fn coherent_state(&self, alpha: Complex64) -> Array1<Complex64> {
        // |α⟩ = exp(-|α|²/2) Σ (α^n / √n!) |n⟩
        let mut state = Array1::zeros(self.cutoff);
        let norm = (-alpha.norm_sqr() / 2.0).exp();
        
        let mut alpha_n = Complex64::new(1.0, 0.0);
        let mut sqrt_factorial = 1.0;
        
        for n in 0..self.cutoff {
            state[n] = Complex64::new(norm, 0.0) * alpha_n / Complex64::new(sqrt_factorial, 0.0);
            alpha_n *= alpha;
            sqrt_factorial *= ((n + 1) as f64).sqrt();
        }
        
        state
    }
    
    fn squeezed_state(&self, r: f64, phi: f64) -> Array1<Complex64> {
        // S(ξ)|0⟩ where ξ = r e^{iφ}
        // Only even Fock states are populated
        let mut state = Array1::zeros(self.cutoff);
        
        let tanh_r = r.tanh();
        let sech_r = 1.0 / r.cosh();
        let phase = Complex64::from_polar(1.0, phi);
        
        let mut coeff = Complex64::new(sech_r.sqrt(), 0.0);
        let factor = -phase * Complex64::new(tanh_r, 0.0);
        
        for n in (0..self.cutoff).step_by(2) {
            state[n] = coeff;
            if n + 2 < self.cutoff {
                // Recurrence for coefficients
                let next_factor = factor * Complex64::new(
                    (((n + 1) * (n + 2)) as f64).sqrt() / ((n / 2 + 1) as f64),
                    0.0
                );
                coeff *= next_factor / Complex64::new(2.0, 0.0);
            }
        }
        
        // Normalize
        let norm: f64 = state.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm > 1e-15 {
            state.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        }
        
        state
    }
    
    fn thermal_state(&self, n_bar: f64) -> Array1<Complex64> {
        // Thermal state is mixed, but we approximate with diagonal
        // For proper treatment, would need density matrix
        let mut state = Array1::zeros(self.cutoff);
        
        // Probability p(n) = n̄^n / (1 + n̄)^{n+1}
        let factor = n_bar / (1.0 + n_bar);
        let norm_factor = 1.0 / (1.0 + n_bar);
        
        for n in 0..self.cutoff {
            let prob = norm_factor * factor.powi(n as i32);
            state[n] = Complex64::new(prob.sqrt(), 0.0);
        }
        
        state
    }
    
    fn displacement_matrix(&self, alpha: Complex64) -> Array2<Complex64> {
        // D(α) in Fock basis
        let n = self.cutoff;
        let mut d = Array2::zeros((n, n));
        
        let norm = (-alpha.norm_sqr() / 2.0).exp();
        
        for m in 0..n {
            for k in 0..n {
                // D_mk = exp(-|α|²/2) * α^{m-k} / √(m!k!) * √(k!/m!) * L_k^{m-k}(|α|²)
                // Simplified: use matrix exponential approximation
                if m == k {
                    d[[m, k]] = Complex64::new(norm, 0.0);
                }
            }
        }
        
        // Better approximation using a†, a
        let a = self.annihilation_matrix();
        let a_dag = a.t().mapv(|x| x.conj());
        
        // D(α) ≈ I + α a† - α* a + O(α²) for small α
        let eye = Array2::from_diag(&Array1::from_elem(n, Complex64::new(1.0, 0.0)));
        let term1 = &a_dag * alpha;
        let term2 = &a * alpha.conj();
        
        &eye + &term1 - &term2
    }
    
    fn squeezing_matrix(&self, r: f64, _phi: f64) -> Array2<Complex64> {
        // S(r) in Fock basis (simplified for real squeezing)
        let n = self.cutoff;
        let mut s = Array2::zeros((n, n));
        
        let cosh_r = r.cosh();
        let sinh_r = r.sinh();
        let tanh_r = r.tanh();
        
        // Diagonal and off-diagonal elements
        for m in 0..n {
            for k in 0..n {
                if (m + k) % 2 == 0 {
                    // Only connects states with same parity
                    if m == k {
                        s[[m, k]] = Complex64::new(1.0 / cosh_r.sqrt(), 0.0);
                    }
                }
            }
        }
        
        s
    }
    
    fn rotation_matrix(&self, theta: f64) -> Array2<Complex64> {
        // R(θ) = exp(iθ n) is diagonal: R_nn = exp(iθn)
        let n = self.cutoff;
        let mut r = Array2::zeros((n, n));
        
        for k in 0..n {
            r[[k, k]] = Complex64::from_polar(1.0, theta * k as f64);
        }
        
        r
    }
    
    fn beam_splitter_matrix(&self, theta: f64, _phi: f64) -> Array2<Complex64> {
        // BS in two-mode Fock basis (simplified)
        let n = self.cutoff;
        let dim = n * n;
        let mut bs = Array2::zeros((dim, dim));
        
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        
        // |m,n⟩ → Σ coefficients |m',n'⟩
        for m1 in 0..n {
            for n1 in 0..n {
                let idx1 = m1 * n + n1;
                
                // Simplified: only diagonal for now
                bs[[idx1, idx1]] = Complex64::new(cos_t, 0.0);
            }
        }
        
        bs
    }
    
    fn two_mode_squeeze_matrix(&self, r: f64, _phi: f64) -> Array2<Complex64> {
        // Two-mode squeezing (simplified)
        let n = self.cutoff;
        let dim = n * n;
        let mut s2 = Array2::zeros((dim, dim));
        
        let cosh_r = r.cosh();
        
        for m in 0..n {
            for k in 0..n {
                let idx = m * n + k;
                s2[[idx, idx]] = Complex64::new(1.0 / cosh_r, 0.0);
            }
        }
        
        s2
    }
    
    fn annihilation_matrix(&self) -> Array2<Complex64> {
        // a|n⟩ = √n |n-1⟩
        let n = self.cutoff;
        let mut a = Array2::zeros((n, n));
        
        for k in 1..n {
            a[[k - 1, k]] = Complex64::new((k as f64).sqrt(), 0.0);
        }
        
        a
    }
    
    fn number_operator(&self, mode: usize) -> Operator {
        // n = a†a
        let a = self.annihilation_matrix();
        let a_dag = a.t().mapv(|x| x.conj());
        let n_local = a_dag.dot(&a);
        
        self.embed_single_mode_op(&n_local, mode)
    }
    
    fn x_quadrature_operator(&self, mode: usize) -> Operator {
        // x = (a + a†)/√2
        let a = self.annihilation_matrix();
        let a_dag = a.t().mapv(|x| x.conj());
        let sqrt2_inv = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        let x_local = (&a + &a_dag).mapv(|x| x * sqrt2_inv);
        
        self.embed_single_mode_op(&x_local, mode)
    }
    
    fn p_quadrature_operator(&self, mode: usize) -> Operator {
        // p = i(a† - a)/√2
        let a = self.annihilation_matrix();
        let a_dag = a.t().mapv(|x| x.conj());
        let factor = Complex64::new(0.0, 1.0 / 2.0_f64.sqrt());
        let p_local = (&a_dag - &a).mapv(|x| x * factor);
        
        self.embed_single_mode_op(&p_local, mode)
    }
    
    fn preparation_operator(&self, mode: usize, target: &Array1<Complex64>) -> Operator {
        // Create operator that prepares target state from vacuum
        // |target⟩⟨0| (simplified - proper implementation needs care)
        let n = self.cutoff;
        let mut op = Array2::zeros((n, n));
        
        for i in 0..n {
            op[[i, 0]] = target[i];
        }
        
        self.embed_single_mode_op(&op, mode)
    }
    
    fn embed_single_mode_op(&self, op: &Array2<Complex64>, mode: usize) -> Operator {
        let total_dim = self.cutoff.pow(self.num_modes as u32);
        let mut full = Array2::zeros((total_dim, total_dim));
        
        for i in 0..total_dim {
            for j in 0..total_dim {
                let mi = self.flat_to_multi(i);
                let mj = self.flat_to_multi(j);
                
                // Check if all modes except `mode` match
                let mut same = true;
                for (k, (&a, &b)) in mi.iter().zip(mj.iter()).enumerate() {
                    if k != mode && a != b {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    full[[i, j]] = op[[mi[mode], mj[mode]]];
                }
            }
        }
        
        Operator::new(full)
    }
    
    fn embed_two_mode_op(&self, op: &Array2<Complex64>, m1: usize, m2: usize) -> Operator {
        let total_dim = self.cutoff.pow(self.num_modes as u32);
        let mut full = Array2::zeros((total_dim, total_dim));
        
        for i in 0..total_dim {
            for j in 0..total_dim {
                let mi = self.flat_to_multi(i);
                let mj = self.flat_to_multi(j);
                
                // Check if all modes except m1, m2 match
                let mut same = true;
                for (k, (&a, &b)) in mi.iter().zip(mj.iter()).enumerate() {
                    if k != m1 && k != m2 && a != b {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    let idx_i = mi[m1] * self.cutoff + mi[m2];
                    let idx_j = mj[m1] * self.cutoff + mj[m2];
                    if idx_i < op.nrows() && idx_j < op.ncols() {
                        full[[i, j]] = op[[idx_i, idx_j]];
                    }
                }
            }
        }
        
        Operator::new(full)
    }
    
    fn flat_to_multi(&self, flat: usize) -> Vec<usize> {
        let mut indices = vec![0; self.num_modes];
        let mut remaining = flat;
        for i in (0..self.num_modes).rev() {
            indices[i] = remaining % self.cutoff;
            remaining /= self.cutoff;
        }
        indices
    }
}

impl QuantumView for CVView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        let dims = substrate.hilbert().subsystem_dims();
        
        // Check all dimensions are equal (homogeneous)
        if dims.is_empty() {
            return Err(Error::InvalidConfiguration("Empty Hilbert space".into()));
        }
        
        let cutoff = dims[0];
        if !dims.iter().all(|&d| d == cutoff) {
            return Err(Error::InvalidConfiguration(
                "CV view requires homogeneous dimensions".into()
            ));
        }
        
        Ok(Self {
            num_modes: dims.len(),
            cutoff,
            substrate,
        })
    }
    
    fn substrate(&self) -> &QuantumSubstrate {
        &self.substrate
    }
    
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate {
        &mut self.substrate
    }
    
    fn into_substrate(self) -> QuantumSubstrate {
        self.substrate
    }
    
    fn paradigm_name(&self) -> &'static str {
        "Continuous Variable (Gaussian)"
    }
    
    fn is_compatible(substrate: &QuantumSubstrate) -> bool {
        // CV is compatible with any homogeneous space with dim > 2
        substrate.hilbert().is_homogeneous() && 
        substrate.hilbert().subsystem_dims().first().map(|&d| d > 2).unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_cv_modes() {
        let view = CVView::new(2, 10).unwrap();
        assert_eq!(view.num_modes(), 2);
        assert_eq!(view.cutoff(), 10);
    }
    
    #[test]
    fn test_vacuum_has_zero_photons() {
        let view = CVView::new(1, 10).unwrap();
        let n = view.mean_photon_number(0);
        assert!(n < 0.01, "Vacuum should have ~0 photons, got {}", n);
    }
    
    #[test]
    fn test_vacuum_quadratures() {
        let view = CVView::new(1, 20).unwrap();
        
        // Vacuum: ⟨x⟩ = ⟨p⟩ = 0
        assert!(view.mean_x(0).abs() < 0.1);
        assert!(view.mean_p(0).abs() < 0.1);
        
        // Vacuum: Var(x) = Var(p) = 0.5
        let var_x = view.variance_x(0);
        let var_p = view.variance_p(0);
        assert!((var_x - 0.5).abs() < 0.2, "Var(x) = {}", var_x);
        assert!((var_p - 0.5).abs() < 0.2, "Var(p) = {}", var_p);
    }
    
    #[test]
    fn test_rotation_preserves_photon_number() {
        let mut view = CVView::new(1, 10).unwrap();
        
        // Prepare Fock state |1⟩
        view.prepare(0, CVState::Fock(1)).unwrap();
        let n_before = view.mean_photon_number(0);
        
        // Rotate
        view.apply(GaussianOp::Rotation { theta: PI / 4.0 }, 0).unwrap();
        let n_after = view.mean_photon_number(0);
        
        // Photon number should be preserved
        assert!((n_before - n_after).abs() < 0.1);
    }
}
