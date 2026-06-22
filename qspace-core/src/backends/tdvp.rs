//! Time-Dependent Variational Principle (TDVP) for MPS
//!
//! TDVP provides a way to evolve Matrix Product States in time
//! while staying on the MPS manifold. Unlike TEBD, TDVP:
//! - Preserves unitarity exactly
//! - Works with long-range interactions
//! - Has no Trotter error

use ndarray::{Array1, Array2, Array3};
use num_complex::Complex64;

/// TDVP configuration
#[derive(Clone, Debug)]
pub struct TDVPConfig {
    /// Maximum bond dimension
    pub max_bond_dim: usize,
    /// SVD truncation cutoff
    pub svd_cutoff: f64,
    /// Time step
    pub dt: f64,
    /// Use two-site TDVP (more accurate but slower)
    pub two_site: bool,
}

impl Default for TDVPConfig {
    fn default() -> Self {
        Self {
            max_bond_dim: 64,
            svd_cutoff: 1e-10,
            dt: 0.01,
            two_site: true,
        }
    }
}

/// Result of a TDVP evolution step
#[derive(Clone, Debug)]
pub struct TDVPStepResult {
    /// Energy after step
    pub energy: f64,
    /// Maximum bond dimension used
    pub max_bond_dim: usize,
    /// Truncation error accumulated
    pub truncation_error: f64,
}

/// TDVP evolver for MPS time evolution
pub struct TDVPEvolver {
    config: TDVPConfig,
    truncation_error: f64,
}

impl TDVPEvolver {
    pub fn new(config: TDVPConfig) -> Self {
        Self {
            config,
            truncation_error: 0.0,
        }
    }

    /// Perform one TDVP sweep (left-to-right then right-to-left)
    pub fn sweep(
        &mut self,
        mps: &mut Vec<Array3<Complex64>>,
        mpo: &[Array4Wrapper],
        dt: f64,
    ) -> TDVPStepResult {
        let n_sites = mps.len();
        
        if self.config.two_site {
            self.two_site_sweep(mps, mpo, dt)
        } else {
            self.one_site_sweep(mps, mpo, dt)
        }
    }

    /// One-site TDVP sweep
    fn one_site_sweep(
        &mut self,
        mps: &mut Vec<Array3<Complex64>>,
        mpo: &[Array4Wrapper],
        dt: f64,
    ) -> TDVPStepResult {
        let n_sites = mps.len();
        let mut energy = 0.0;
        let mut max_bond = 0;

        // Left-to-right sweep
        for site in 0..n_sites {
            // Build effective Hamiltonian for site
            let h_eff = self.build_effective_hamiltonian_1site(mps, mpo, site);
            
            // Evolve local tensor: A' = exp(-i H_eff dt/2) A
            let a_flat = flatten_tensor(&mps[site]);
            let a_evolved = self.local_evolution(&h_eff, &a_flat, dt / 2.0);
            mps[site] = unflatten_tensor(&a_evolved, mps[site].dim());
            
            // QR decomposition and move orthogonality center right
            if site < n_sites - 1 {
                let (q, r) = self.qr_right(&mps[site]);
                mps[site] = q;
                
                // Evolve the bond: C' = exp(+i H_bond dt/2) C
                let c_evolved = self.bond_evolution_right(mps, mpo, site, &r, dt / 2.0);
                
                // Absorb into next site
                mps[site + 1] = self.absorb_left(&c_evolved, &mps[site + 1]);
            }
            
            max_bond = max_bond.max(mps[site].dim().0.max(mps[site].dim().2));
        }

        // Right-to-left sweep
        for site in (0..n_sites).rev() {
            let h_eff = self.build_effective_hamiltonian_1site(mps, mpo, site);
            
            let a_flat = flatten_tensor(&mps[site]);
            let a_evolved = self.local_evolution(&h_eff, &a_flat, dt / 2.0);
            mps[site] = unflatten_tensor(&a_evolved, mps[site].dim());
            
            if site > 0 {
                let (l, q) = self.lq_left(&mps[site]);
                mps[site] = q;
                
                let c_evolved = self.bond_evolution_left(mps, mpo, site, &l, dt / 2.0);
                mps[site - 1] = self.absorb_right(&mps[site - 1], &c_evolved);
            }
        }

        // Compute energy
        energy = self.compute_energy(mps, mpo);

        TDVPStepResult {
            energy,
            max_bond_dim: max_bond,
            truncation_error: self.truncation_error,
        }
    }

    /// Two-site TDVP sweep (more accurate)
    fn two_site_sweep(
        &mut self,
        mps: &mut Vec<Array3<Complex64>>,
        mpo: &[Array4Wrapper],
        dt: f64,
    ) -> TDVPStepResult {
        let n_sites = mps.len();
        let mut energy = 0.0;
        let mut max_bond = 0;

        // Left-to-right sweep
        for site in 0..n_sites - 1 {
            // Merge two sites
            let two_site = self.merge_sites(&mps[site], &mps[site + 1]);
            
            // Build two-site effective Hamiltonian
            let h_eff = self.build_effective_hamiltonian_2site(mps, mpo, site);
            
            // Evolve: Θ' = exp(-i H_eff dt/2) Θ
            let theta_flat = flatten_tensor_4d(&two_site);
            let theta_evolved = self.local_evolution(&h_eff, &theta_flat, dt / 2.0);
            
            // SVD split back into two sites
            let (a_new, s, b_new, trunc_err) = self.svd_split(
                &theta_evolved,
                two_site.dim(),
                self.config.max_bond_dim,
                self.config.svd_cutoff,
            );
            self.truncation_error += trunc_err;
            
            mps[site] = a_new;
            mps[site + 1] = self.absorb_singular_left(&s, &b_new);
            
            max_bond = max_bond.max(s.len());
        }

        // Right-to-left sweep
        for site in (0..n_sites - 1).rev() {
            let two_site = self.merge_sites(&mps[site], &mps[site + 1]);
            let h_eff = self.build_effective_hamiltonian_2site(mps, mpo, site);
            
            let theta_flat = flatten_tensor_4d(&two_site);
            let theta_evolved = self.local_evolution(&h_eff, &theta_flat, dt / 2.0);
            
            let (a_new, s, b_new, trunc_err) = self.svd_split(
                &theta_evolved,
                two_site.dim(),
                self.config.max_bond_dim,
                self.config.svd_cutoff,
            );
            self.truncation_error += trunc_err;
            
            mps[site] = self.absorb_singular_right(&a_new, &s);
            mps[site + 1] = b_new;
        }

        energy = self.compute_energy(mps, mpo);

        TDVPStepResult {
            energy,
            max_bond_dim: max_bond,
            truncation_error: self.truncation_error,
        }
    }

    /// Local time evolution using Lanczos
    fn local_evolution(
        &self,
        h_eff: &Array2<Complex64>,
        state: &Array1<Complex64>,
        dt: f64,
    ) -> Array1<Complex64> {
        // Use Lanczos for exp(-i H dt) |ψ⟩
        let n = state.len();
        let krylov_dim = 10.min(n);
        
        // Build Krylov subspace
        let mut v = vec![Array1::zeros(n); krylov_dim];
        let mut alpha = vec![0.0; krylov_dim];
        let mut beta = vec![0.0; krylov_dim];
        
        // Normalize initial vector
        let norm: f64 = state.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            return state.clone();
        }
        v[0] = state.mapv(|x| x / Complex64::new(norm, 0.0));
        
        // Lanczos iteration
        for j in 0..krylov_dim {
            let w = h_eff.dot(&v[j]);
            
            alpha[j] = v[j].iter().zip(w.iter())
                .map(|(a, b)| (a.conj() * b).re)
                .sum();
            
            let mut w_orth = w.clone();
            w_orth = &w_orth - &v[j].mapv(|x| x * Complex64::new(alpha[j], 0.0));
            
            if j > 0 {
                w_orth = &w_orth - &v[j-1].mapv(|x| x * Complex64::new(beta[j-1], 0.0));
            }
            
            if j < krylov_dim - 1 {
                beta[j] = w_orth.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
                if beta[j] > 1e-12 {
                    v[j+1] = w_orth.mapv(|x| x / Complex64::new(beta[j], 0.0));
                } else {
                    break;
                }
            }
        }
        
        // Build tridiagonal matrix and exponentiate
        let mut t_mat = Array2::zeros((krylov_dim, krylov_dim));
        for j in 0..krylov_dim {
            t_mat[[j, j]] = Complex64::new(alpha[j], 0.0);
            if j < krylov_dim - 1 {
                t_mat[[j, j+1]] = Complex64::new(beta[j], 0.0);
                t_mat[[j+1, j]] = Complex64::new(beta[j], 0.0);
            }
        }
        
        // exp(-i T dt)
        let exp_t = matrix_exp_hermitian(&t_mat, -dt);
        
        // Result = norm * V * exp(-i T dt) * e_1
        let mut result = Array1::zeros(n);
        for j in 0..krylov_dim {
            let coeff = exp_t[[j, 0]] * Complex64::new(norm, 0.0);
            result = &result + &v[j].mapv(|x| x * coeff);
        }
        
        result
    }

    // Placeholder methods - would need full implementation
    fn build_effective_hamiltonian_1site(
        &self,
        _mps: &[Array3<Complex64>],
        _mpo: &[Array4Wrapper],
        _site: usize,
    ) -> Array2<Complex64> {
        Array2::zeros((1, 1))
    }

    fn build_effective_hamiltonian_2site(
        &self,
        _mps: &[Array3<Complex64>],
        _mpo: &[Array4Wrapper],
        _site: usize,
    ) -> Array2<Complex64> {
        Array2::zeros((1, 1))
    }

    fn qr_right(&self, tensor: &Array3<Complex64>) -> (Array3<Complex64>, Array2<Complex64>) {
        let (bl, d, br) = tensor.dim();
        (tensor.clone(), Array2::eye(br).mapv(|x| Complex64::new(x, 0.0)))
    }

    fn lq_left(&self, tensor: &Array3<Complex64>) -> (Array2<Complex64>, Array3<Complex64>) {
        let (bl, d, br) = tensor.dim();
        (Array2::eye(bl).mapv(|x| Complex64::new(x, 0.0)), tensor.clone())
    }

    fn bond_evolution_right(
        &self,
        _mps: &[Array3<Complex64>],
        _mpo: &[Array4Wrapper],
        _site: usize,
        r: &Array2<Complex64>,
        _dt: f64,
    ) -> Array2<Complex64> {
        r.clone()
    }

    fn bond_evolution_left(
        &self,
        _mps: &[Array3<Complex64>],
        _mpo: &[Array4Wrapper],
        _site: usize,
        l: &Array2<Complex64>,
        _dt: f64,
    ) -> Array2<Complex64> {
        l.clone()
    }

    fn absorb_left(
        &self,
        c: &Array2<Complex64>,
        tensor: &Array3<Complex64>,
    ) -> Array3<Complex64> {
        tensor.clone()
    }

    fn absorb_right(
        &self,
        tensor: &Array3<Complex64>,
        c: &Array2<Complex64>,
    ) -> Array3<Complex64> {
        tensor.clone()
    }

    fn merge_sites(
        &self,
        a: &Array3<Complex64>,
        b: &Array3<Complex64>,
    ) -> Array4Wrapper {
        let (bl_a, d_a, br_a) = a.dim();
        let (bl_b, d_b, br_b) = b.dim();
        Array4Wrapper {
            data: Array2::zeros((bl_a * d_a, d_b * br_b)),
            dims: (bl_a, d_a, d_b, br_b),
        }
    }

    fn svd_split(
        &self,
        theta: &Array1<Complex64>,
        dims: (usize, usize, usize, usize),
        max_bond: usize,
        cutoff: f64,
    ) -> (Array3<Complex64>, Vec<f64>, Array3<Complex64>, f64) {
        let (bl, d1, d2, br) = dims;
        (
            Array3::zeros((bl, d1, 1)),
            vec![1.0],
            Array3::zeros((1, d2, br)),
            0.0,
        )
    }

    fn absorb_singular_left(
        &self,
        s: &[f64],
        b: &Array3<Complex64>,
    ) -> Array3<Complex64> {
        b.clone()
    }

    fn absorb_singular_right(
        &self,
        a: &Array3<Complex64>,
        s: &[f64],
    ) -> Array3<Complex64> {
        a.clone()
    }

    fn compute_energy(
        &self,
        _mps: &[Array3<Complex64>],
        _mpo: &[Array4Wrapper],
    ) -> f64 {
        0.0
    }
}

/// Wrapper for 4D tensor (MPO element)
#[derive(Clone)]
pub struct Array4Wrapper {
    pub data: Array2<Complex64>,
    pub dims: (usize, usize, usize, usize),
}

impl Array4Wrapper {
    pub fn dim(&self) -> (usize, usize, usize, usize) {
        self.dims
    }
}

fn flatten_tensor(t: &Array3<Complex64>) -> Array1<Complex64> {
    Array1::from_iter(t.iter().cloned())
}

fn unflatten_tensor(v: &Array1<Complex64>, dims: (usize, usize, usize)) -> Array3<Complex64> {
    let mut t = Array3::zeros(dims);
    for (i, val) in v.iter().enumerate() {
        let bl = dims.0;
        let d = dims.1;
        let br = dims.2;
        let idx_bl = i / (d * br);
        let idx_d = (i / br) % d;
        let idx_br = i % br;
        if idx_bl < bl {
            t[[idx_bl, idx_d, idx_br]] = *val;
        }
    }
    t
}

fn flatten_tensor_4d(t: &Array4Wrapper) -> Array1<Complex64> {
    Array1::from_iter(t.data.iter().cloned())
}

/// Matrix exponential for Hermitian matrix
fn matrix_exp_hermitian(h: &Array2<Complex64>, t: f64) -> Array2<Complex64> {
    let n = h.nrows();
    let mut result = Array2::eye(n).mapv(|x| Complex64::new(x, 0.0));
    let mut term = result.clone();
    let ht = h.mapv(|x| x * Complex64::new(0.0, t));
    
    for k in 1..30 {
        term = term.dot(&ht) / Complex64::new(k as f64, 0.0);
        result = &result + &term;
        
        let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
    }
    
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tdvp_config_default() {
        let config = TDVPConfig::default();
        assert_eq!(config.max_bond_dim, 64);
        assert!(config.two_site);
    }

    #[test]
    fn test_tdvp_evolver_creation() {
        let config = TDVPConfig::default();
        let evolver = TDVPEvolver::new(config);
        assert_eq!(evolver.truncation_error, 0.0);
    }

    #[test]
    fn test_matrix_exp_identity() {
        let n = 4;
        let h = Array2::zeros((n, n));
        let exp_h = matrix_exp_hermitian(&h, 1.0);
        
        for i in 0..n {
            for j in 0..n {
                let expected = if i == j { 1.0 } else { 0.0 };
                assert!((exp_h[[i, j]].re - expected).abs() < 1e-10);
                assert!(exp_h[[i, j]].im.abs() < 1e-10);
            }
        }
    }

    #[test]
    fn test_flatten_unflatten() {
        let dims = (2, 3, 4);
        let mut t = Array3::zeros(dims);
        for i in 0..dims.0 {
            for j in 0..dims.1 {
                for k in 0..dims.2 {
                    t[[i, j, k]] = Complex64::new((i + j + k) as f64, 0.0);
                }
            }
        }
        
        let flat = flatten_tensor(&t);
        let restored = unflatten_tensor(&flat, dims);
        
        for i in 0..dims.0 {
            for j in 0..dims.1 {
                for k in 0..dims.2 {
                    assert!((t[[i, j, k]] - restored[[i, j, k]]).norm() < 1e-10);
                }
            }
        }
    }

    #[test]
    fn test_lanczos_evolution_preserves_norm() {
        let config = TDVPConfig::default();
        let evolver = TDVPEvolver::new(config);
        
        // Simple diagonal Hamiltonian
        let n = 8;
        let mut h = Array2::zeros((n, n));
        for i in 0..n {
            h[[i, i]] = Complex64::new(i as f64, 0.0);
        }
        
        // Initial state
        let mut psi = Array1::zeros(n);
        psi[0] = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        psi[1] = Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0);
        
        let norm_before: f64 = psi.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        
        let psi_evolved = evolver.local_evolution(&h, &psi, 0.1);
        
        let norm_after: f64 = psi_evolved.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        
        assert!((norm_before - norm_after).abs() < 1e-10,
                "Norm changed: {} -> {}", norm_before, norm_after);
    }
}
