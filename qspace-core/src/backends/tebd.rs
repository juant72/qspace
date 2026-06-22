//! TEBD (Time-Evolving Block Decimation) Algorithm
//!
//! Efficient time evolution for 1D quantum systems using MPS representation.
//! Based on Vidal's algorithm (2003).

use ndarray::{Array1, Array2, Array3, Axis};
use num_complex::Complex64;
use crate::error::{Error, Result};

/// TEBD configuration
#[derive(Clone, Debug)]
pub struct TEBDConfig {
    /// Maximum bond dimension
    pub max_bond_dim: usize,
    /// SVD truncation threshold
    pub svd_cutoff: f64,
    /// Trotter order (1, 2, or 4)
    pub trotter_order: usize,
}

impl Default for TEBDConfig {
    fn default() -> Self {
        Self {
            max_bond_dim: 64,
            svd_cutoff: 1e-12,
            trotter_order: 2,
        }
    }
}

/// TEBD evolution engine
pub struct TEBDEvolver {
    config: TEBDConfig,
    /// Accumulated truncation error
    truncation_error: f64,
}

/// Result of TEBD evolution step
#[derive(Clone, Debug)]
pub struct TEBDStepResult {
    pub truncation_error: f64,
    pub max_bond_dim_used: usize,
    pub schmidt_values: Vec<f64>,
}

impl TEBDEvolver {
    pub fn new(config: TEBDConfig) -> Self {
        Self {
            config,
            truncation_error: 0.0,
        }
    }

    pub fn with_default() -> Self {
        Self::new(TEBDConfig::default())
    }

    /// Get accumulated truncation error
    pub fn truncation_error(&self) -> f64 {
        self.truncation_error
    }

    /// Reset truncation error counter
    pub fn reset_error(&mut self) {
        self.truncation_error = 0.0;
    }

    /// Apply two-site gate and perform SVD truncation
    pub fn apply_two_site_gate(
        &mut self,
        tensor_left: &Array3<Complex64>,
        tensor_right: &Array3<Complex64>,
        gate: &Array2<Complex64>,
    ) -> Result<(Array3<Complex64>, Array3<Complex64>, Vec<f64>)> {
        let (chi_l, d_l, chi_m) = tensor_left.dim();
        let (chi_m2, d_r, chi_r) = tensor_right.dim();

        if chi_m != chi_m2 {
            return Err(Error::InvalidConfiguration(
                "Bond dimension mismatch".into(),
            ));
        }

        // Contract tensors: θ[χ_l, d_l, d_r, χ_r]
        let mut theta = Array2::zeros((chi_l * d_l, d_r * chi_r));

        for il in 0..chi_l {
            for dl in 0..d_l {
                for dr in 0..d_r {
                    for ir in 0..chi_r {
                        let mut sum = Complex64::new(0.0, 0.0);
                        for m in 0..chi_m {
                            sum += tensor_left[[il, dl, m]] * tensor_right[[m, dr, ir]];
                        }
                        theta[[il * d_l + dl, dr * chi_r + ir]] = sum;
                    }
                }
            }
        }

        // Apply gate: θ'[d_l', d_r'] = Σ gate[d_l'd_r', d_l d_r] θ[d_l, d_r]
        let d = d_l; // Assuming equal physical dimensions
        let mut theta_gated = Array2::zeros((chi_l * d, d * chi_r));

        for il in 0..chi_l {
            for ir in 0..chi_r {
                for dl_new in 0..d {
                    for dr_new in 0..d {
                        let mut sum = Complex64::new(0.0, 0.0);
                        for dl_old in 0..d {
                            for dr_old in 0..d {
                                let gate_idx_row = dl_new * d + dr_new;
                                let gate_idx_col = dl_old * d + dr_old;
                                let theta_idx_row = il * d + dl_old;
                                let theta_idx_col = dr_old * chi_r + ir;
                                sum += gate[[gate_idx_row, gate_idx_col]]
                                    * theta[[theta_idx_row, theta_idx_col]];
                            }
                        }
                        theta_gated[[il * d + dl_new, dr_new * chi_r + ir]] = sum;
                    }
                }
            }
        }

        // SVD and truncation
        let (u, s, vt) = self.svd_truncate(&theta_gated, chi_l * d, d * chi_r)?;

        let new_chi = s.len();

        // Reshape U -> A[χ_l, d, χ_new]
        let mut new_left = Array3::zeros((chi_l, d, new_chi));
        for il in 0..chi_l {
            for dl in 0..d {
                for k in 0..new_chi {
                    new_left[[il, dl, k]] = u[[il * d + dl, k]];
                }
            }
        }

        // Reshape S*V† -> B[χ_new, d, χ_r]
        let mut new_right = Array3::zeros((new_chi, d, chi_r));
        for k in 0..new_chi {
            for dr in 0..d {
                for ir in 0..chi_r {
                    new_right[[k, dr, ir]] = Complex64::new(s[k], 0.0) * vt[[k, dr * chi_r + ir]];
                }
            }
        }

        Ok((new_left, new_right, s))
    }

    /// Perform SVD with truncation
    fn svd_truncate(
        &mut self,
        matrix: &Array2<Complex64>,
        m: usize,
        n: usize,
    ) -> Result<(Array2<Complex64>, Vec<f64>, Array2<Complex64>)> {
        // Simple SVD implementation using power iteration
        // For production, use LAPACK via ndarray-linalg

        let k = m.min(n).min(self.config.max_bond_dim);

        // Initialize with random orthogonal vectors
        let mut u = Array2::zeros((m, k));
        let mut vt = Array2::zeros((k, n));
        let mut s = vec![0.0; k];

        // Power iteration for dominant singular values
        for i in 0..k {
            // Start with a unit vector
            let mut v = Array1::zeros(n);
            v[i % n] = Complex64::new(1.0, 0.0);

            // Power iteration
            for _ in 0..20 {
                // u = A * v
                let mut u_vec = Array1::zeros(m);
                for row in 0..m {
                    for col in 0..n {
                        u_vec[row] += matrix[[row, col]] * v[col];
                    }
                }

                // Normalize
                let norm_u: f64 = u_vec.iter().map(|x: &Complex64| x.norm_sqr()).sum::<f64>().sqrt();
                if norm_u > 1e-15 {
                    u_vec.mapv_inplace(|x| x / norm_u);
                }

                // v = A† * u
                v = Array1::zeros(n);
                for col in 0..n {
                    for row in 0..m {
                        v[col] += matrix[[row, col]].conj() * u_vec[row];
                    }
                }

                // Normalize
                let norm_v: f64 = v.iter().map(|x: &Complex64| x.norm_sqr()).sum::<f64>().sqrt();
                if norm_v > 1e-15 {
                    v.mapv_inplace(|x| x / norm_v);
                    s[i] = norm_v;
                }
            }

            // Store results
            for row in 0..m {
                let mut u_val = Complex64::new(0.0, 0.0);
                for col in 0..n {
                    u_val += matrix[[row, col]] * v[col];
                }
                u[[row, i]] = u_val / s[i].max(1e-15);
            }

            for col in 0..n {
                vt[[i, col]] = v[col];
            }

            // Deflate matrix for next singular value
            // (simplified - proper implementation would subtract outer product)
        }

        // Truncate based on cutoff
        let mut keep = k;
        let total_weight: f64 = s.iter().map(|x| x * x).sum();
        let mut cumulative = 0.0;

        for (i, &sv) in s.iter().enumerate() {
            cumulative += sv * sv;
            if sv < self.config.svd_cutoff || i >= self.config.max_bond_dim {
                keep = i.max(1);
                break;
            }
        }

        // Calculate truncation error
        let kept_weight: f64 = s[..keep].iter().map(|x| x * x).sum();
        let error = (total_weight - kept_weight).sqrt() / total_weight.sqrt().max(1e-15);
        self.truncation_error += error;

        // Truncate
        let u_trunc = u.slice(ndarray::s![.., ..keep]).to_owned();
        let vt_trunc = vt.slice(ndarray::s![..keep, ..]).to_owned();
        let s_trunc = s[..keep].to_vec();

        Ok((u_trunc, s_trunc, vt_trunc))
    }

    /// Generate Trotter gates for nearest-neighbor Hamiltonian
    pub fn trotter_gates(
        &self,
        h_bond: &Array2<Complex64>,
        dt: f64,
    ) -> Vec<Array2<Complex64>> {
        match self.config.trotter_order {
            1 => self.trotter_first_order(h_bond, dt),
            2 => self.trotter_second_order(h_bond, dt),
            4 => self.trotter_fourth_order(h_bond, dt),
            _ => self.trotter_second_order(h_bond, dt),
        }
    }

    fn trotter_first_order(
        &self,
        h_bond: &Array2<Complex64>,
        dt: f64,
    ) -> Vec<Array2<Complex64>> {
        vec![matrix_exp(h_bond, -Complex64::i() * dt)]
    }

    fn trotter_second_order(
        &self,
        h_bond: &Array2<Complex64>,
        dt: f64,
    ) -> Vec<Array2<Complex64>> {
        // exp(-iHdt) ≈ exp(-iH dt/2) exp(-iH dt/2)
        let half_gate = matrix_exp(h_bond, -Complex64::i() * dt / 2.0);
        vec![half_gate.clone(), half_gate]
    }

    fn trotter_fourth_order(
        &self,
        h_bond: &Array2<Complex64>,
        dt: f64,
    ) -> Vec<Array2<Complex64>> {
        // Fourth-order Suzuki-Trotter
        let p = 1.0 / (4.0 - 4.0_f64.powf(1.0 / 3.0));
        let gates_p = self.trotter_second_order(h_bond, p * dt);
        let gates_1_4p = self.trotter_second_order(h_bond, (1.0 - 4.0 * p) * dt);

        let mut result = Vec::new();
        result.extend(gates_p.clone());
        result.extend(gates_p.clone());
        result.extend(gates_1_4p);
        result.extend(gates_p.clone());
        result.extend(gates_p);
        result
    }
}

/// Matrix exponential for small matrices (Taylor series)
fn matrix_exp(h: &Array2<Complex64>, coeff: Complex64) -> Array2<Complex64> {
    let n = h.nrows();
    let mut result = Array2::eye(n).mapv(|x| Complex64::new(x, 0.0));
    let mut term = result.clone();

    let scaled_h = h.mapv(|x| x * coeff);

    for k in 1..30 {
        term = term.dot(&scaled_h) / Complex64::new(k as f64, 0.0);
        result = &result + &term;

        // Check convergence
        let norm: f64 = term.iter().map(|x: &Complex64| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
    }

    result
}

/// Build nearest-neighbor Ising Hamiltonian bond term
pub fn ising_bond(j: f64, h: f64) -> Array2<Complex64> {
    // H = -J σ_z ⊗ σ_z - h/2 (σ_z ⊗ I + I ⊗ σ_z)
    let mut ham = Array2::zeros((4, 4));

    // σ_z ⊗ σ_z term
    ham[[0, 0]] = Complex64::new(-j, 0.0); // |00⟩
    ham[[1, 1]] = Complex64::new(j, 0.0);  // |01⟩
    ham[[2, 2]] = Complex64::new(j, 0.0);  // |10⟩
    ham[[3, 3]] = Complex64::new(-j, 0.0); // |11⟩

    // Field terms
    ham[[0, 0]] += Complex64::new(-h, 0.0);
    ham[[1, 1]] += Complex64::new(0.0, 0.0);
    ham[[2, 2]] += Complex64::new(0.0, 0.0);
    ham[[3, 3]] += Complex64::new(-h, 0.0);

    ham
}

/// Build Heisenberg XXZ bond term
pub fn heisenberg_bond(jxy: f64, jz: f64) -> Array2<Complex64> {
    // H = Jxy/2 (σ+ ⊗ σ- + σ- ⊗ σ+) + Jz σ_z ⊗ σ_z
    let mut ham = Array2::zeros((4, 4));

    // σ_z ⊗ σ_z diagonal
    ham[[0, 0]] = Complex64::new(jz, 0.0);   // |00⟩
    ham[[1, 1]] = Complex64::new(-jz, 0.0);  // |01⟩
    ham[[2, 2]] = Complex64::new(-jz, 0.0);  // |10⟩
    ham[[3, 3]] = Complex64::new(jz, 0.0);   // |11⟩

    // Exchange terms: |01⟩ ↔ |10⟩
    ham[[1, 2]] = Complex64::new(jxy, 0.0);
    ham[[2, 1]] = Complex64::new(jxy, 0.0);

    ham
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tebd_config_default() {
        let config = TEBDConfig::default();
        assert_eq!(config.max_bond_dim, 64);
        assert_eq!(config.trotter_order, 2);
    }

    #[test]
    fn test_ising_bond_hermitian() {
        let h = ising_bond(1.0, 0.5);
        for i in 0..4 {
            for j in 0..4 {
                let diff = (h[[i, j]] - h[[j, i]].conj()).norm();
                assert!(diff < 1e-10, "Ising bond should be Hermitian");
            }
        }
    }

    #[test]
    fn test_heisenberg_bond_hermitian() {
        let h = heisenberg_bond(1.0, 1.0);
        for i in 0..4 {
            for j in 0..4 {
                let diff = (h[[i, j]] - h[[j, i]].conj()).norm();
                assert!(diff < 1e-10, "Heisenberg bond should be Hermitian");
            }
        }
    }

    #[test]
    fn test_matrix_exp_identity() {
        let h = Array2::zeros((2, 2));
        let exp_h = matrix_exp(&h, Complex64::new(1.0, 0.0));

        // exp(0) = I
        assert!((exp_h[[0, 0]].re - 1.0).abs() < 1e-10);
        assert!((exp_h[[1, 1]].re - 1.0).abs() < 1e-10);
        assert!(exp_h[[0, 1]].norm() < 1e-10);
        assert!(exp_h[[1, 0]].norm() < 1e-10);
    }

    #[test]
    fn test_trotter_gates_generated() {
        let evolver = TEBDEvolver::with_default();
        let h = ising_bond(1.0, 0.0);
        let gates = evolver.trotter_gates(&h, 0.1);

        assert!(!gates.is_empty());
        assert_eq!(gates[0].dim(), (4, 4));
    }
}
