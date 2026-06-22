//! Krylov subspace methods for efficient time evolution
//!
//! Implements the Lanczos algorithm for computing exp(-iHt)|ψ⟩
//! without explicitly computing the full matrix exponential.
//! This provides O(n*k) complexity instead of O(n³) for dense matrices.

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use sprs::CsMat;

/// Krylov subspace propagator
pub struct KrylovPropagator {
    /// Maximum Krylov dimension
    max_krylov_dim: usize,
    /// Convergence tolerance
    tolerance: f64,
}

impl KrylovPropagator {
    /// Create a new Krylov propagator
    pub fn new(max_krylov_dim: usize, tolerance: f64) -> Self {
        Self {
            max_krylov_dim,
            tolerance,
        }
    }
    
    /// Compute exp(-i*H*dt)|ψ⟩ using Lanczos algorithm
    ///
    /// This builds a Krylov subspace K_m = span{|ψ⟩, H|ψ⟩, H²|ψ⟩, ...}
    /// and computes the exponential in this reduced space.
    pub fn propagate_sparse(
        &self,
        h: &CsMat<Complex64>,
        psi: &Array1<Complex64>,
        dt: f64,
    ) -> Array1<Complex64> {
        let n = psi.len();
        let m = self.max_krylov_dim.min(n);
        
        // Lanczos vectors
        let mut v: Vec<Array1<Complex64>> = Vec::with_capacity(m + 1);
        
        // Tridiagonal matrix elements
        let mut alpha: Vec<f64> = Vec::with_capacity(m);
        let mut beta: Vec<f64> = Vec::with_capacity(m);
        
        // Normalize initial vector
        let norm_psi = psi.mapv(|x| x.norm_sqr()).sum().sqrt();
        if norm_psi < 1e-15 {
            return psi.clone();
        }
        
        v.push(psi.mapv(|x| x / Complex64::new(norm_psi, 0.0)));
        
        // Lanczos iteration
        for j in 0..m {
            // w = H * v[j]
            let mut w = sparse_matvec(h, &v[j]);
            
            // α_j = ⟨v_j|w⟩ (should be real for Hermitian H)
            let alpha_j: Complex64 = v[j].iter()
                .zip(w.iter())
                .map(|(a, b)| a.conj() * b)
                .sum();
            alpha.push(alpha_j.re);
            
            // w = w - α_j * v_j
            w = w - Complex64::new(alpha_j.re, 0.0) * &v[j];
            
            // w = w - β_{j-1} * v_{j-1}
            if j > 0 {
                w = w - Complex64::new(beta[j - 1], 0.0) * &v[j - 1];
            }
            
            // β_j = ||w||
            let beta_j = w.mapv(|x| x.norm_sqr()).sum().sqrt();
            
            // Check for convergence (happy breakdown)
            if beta_j < self.tolerance {
                break;
            }
            
            beta.push(beta_j);
            
            // v_{j+1} = w / β_j
            v.push(w.mapv(|x| x / Complex64::new(beta_j, 0.0)));
        }
        
        let k = alpha.len();
        
        // Build tridiagonal matrix T
        let mut t = Array2::<Complex64>::zeros((k, k));
        for i in 0..k {
            t[[i, i]] = Complex64::new(alpha[i], 0.0);
            if i + 1 < k && i < beta.len() {
                t[[i, i + 1]] = Complex64::new(beta[i], 0.0);
                t[[i + 1, i]] = Complex64::new(beta[i], 0.0);
            }
        }
        
        // Compute exp(-i*T*dt) using eigendecomposition
        // For small k, this is efficient
        let exp_t = matrix_exp_minus_i(&t, dt);
        
        // Result = ||ψ|| * V * exp(-iT*dt) * e_1
        // where e_1 = [1, 0, 0, ...]
        let mut result = Array1::<Complex64>::zeros(n);
        
        for j in 0..k {
            let coeff = exp_t[[j, 0]] * Complex64::new(norm_psi, 0.0);
            result = result + coeff * &v[j];
        }
        
        result
    }
    
    /// Propagate a density matrix: ρ(t+dt) = exp(-iHt) ρ exp(iHt)
    /// Using vectorization: vec(ρ') = exp(-i(H⊗I - I⊗H*)t) vec(ρ)
    pub fn propagate_density_matrix(
        &self,
        h: &CsMat<Complex64>,
        rho: &Array2<Complex64>,
        dt: f64,
    ) -> Array2<Complex64> {
        let n = rho.nrows();
        
        // For small systems, use direct method
        if n <= 64 {
            return self.propagate_density_direct(h, rho, dt);
        }
        
        // For larger systems, propagate each column
        let mut result = Array2::<Complex64>::zeros((n, n));
        
        // exp(-iHt) ρ
        for j in 0..n {
            let col = rho.column(j).to_owned();
            let new_col = self.propagate_sparse(h, &col, dt);
            result.column_mut(j).assign(&new_col);
        }
        
        // result * exp(iHt) = (exp(-iHt) result†)†
        let result_dag = result.t().mapv(|x| x.conj()).to_owned();
        let mut final_result = Array2::<Complex64>::zeros((n, n));
        
        for j in 0..n {
            let col = result_dag.column(j).to_owned();
            let new_col = self.propagate_sparse(h, &col, dt);
            final_result.column_mut(j).assign(&new_col);
        }
        
        final_result.t().mapv(|x| x.conj()).to_owned()
    }
    
    /// Direct propagation for small density matrices
    fn propagate_density_direct(
        &self,
        h: &CsMat<Complex64>,
        rho: &Array2<Complex64>,
        dt: f64,
    ) -> Array2<Complex64> {
        let n = rho.nrows();
        
        // Convert sparse H to dense for small systems
        let h_dense = sparse_to_dense(h, n);
        
        // Compute exp(-iHt)
        let u = matrix_exp_minus_i(&h_dense, dt);
        let u_dag = u.t().mapv(|x| x.conj());
        
        // ρ' = U ρ U†
        u.dot(rho).dot(&u_dag)
    }
}

/// Sparse matrix-vector multiplication
fn sparse_matvec(a: &CsMat<Complex64>, x: &Array1<Complex64>) -> Array1<Complex64> {
    let n = x.len();
    let mut result = Array1::<Complex64>::zeros(n);
    
    for (i, row) in a.outer_iterator().enumerate() {
        let mut sum = Complex64::new(0.0, 0.0);
        for (j, &val) in row.iter() {
            sum += val * x[j];
        }
        result[i] = sum;
    }
    
    result
}

/// Convert sparse matrix to dense
fn sparse_to_dense(a: &CsMat<Complex64>, n: usize) -> Array2<Complex64> {
    let mut dense = Array2::<Complex64>::zeros((n, n));
    
    for (i, row) in a.outer_iterator().enumerate() {
        for (j, &val) in row.iter() {
            dense[[i, j]] = val;
        }
    }
    
    dense
}

/// Compute exp(-i*A*t) for a Hermitian matrix A
/// Uses eigendecomposition for small matrices
fn matrix_exp_minus_i(a: &Array2<Complex64>, t: f64) -> Array2<Complex64> {
    let n = a.nrows();
    
    if n == 0 {
        return Array2::zeros((0, 0));
    }
    
    if n == 1 {
        let phase = Complex64::new(0.0, -a[[0, 0]].re * t);
        let mut result = Array2::zeros((1, 1));
        result[[0, 0]] = phase.exp();
        return result;
    }
    
    // For small matrices, use power series
    if n <= 16 {
        return matrix_exp_power_series(a, t);
    }
    
    // For larger matrices, use Padé approximation
    matrix_exp_pade(a, t)
}

/// Power series expansion of exp(-i*A*t)
fn matrix_exp_power_series(a: &Array2<Complex64>, t: f64) -> Array2<Complex64> {
    let n = a.nrows();
    let i_unit = Complex64::i();
    let minus_i_t = -i_unit * Complex64::new(t, 0.0);
    
    // exp(-iAt) = Σ (-iAt)^k / k!
    let mut result = Array2::<Complex64>::eye(n);
    let mut term = Array2::<Complex64>::eye(n);
    let a_scaled = a.mapv(|x| x * minus_i_t);
    
    for k in 1..50 {
        term = term.dot(&a_scaled) / Complex64::new(k as f64, 0.0);
        result = result + &term;
        
        // Check convergence
        let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
    }
    
    result
}

/// Padé approximation for matrix exponential
fn matrix_exp_pade(a: &Array2<Complex64>, t: f64) -> Array2<Complex64> {
    let n = a.nrows();
    let i_unit = Complex64::i();
    let a_scaled = a.mapv(|x| -i_unit * x * Complex64::new(t, 0.0));
    
    // Scale matrix to reduce norm
    let norm: f64 = a_scaled.iter().map(|x| x.norm()).sum::<f64>() / (n * n) as f64;
    let s = (norm.log2().ceil().max(0.0)) as u32;
    let scale = 2.0_f64.powi(s as i32);
    let a_s = a_scaled.mapv(|x| x / Complex64::new(scale, 0.0));
    
    // Padé(6,6) coefficients
    let c = [1.0, 0.5, 1.0/12.0, 1.0/120.0, 1.0/1680.0, 1.0/30240.0, 1.0/665280.0];
    
    let eye = Array2::<Complex64>::eye(n);
    let a2 = a_s.dot(&a_s);
    let a4 = a2.dot(&a2);
    let a6 = a4.dot(&a2);
    
    // U = A(c1*I + c3*A² + c5*A⁴)
    let u_inner = &eye * Complex64::new(c[1], 0.0) 
        + &a2 * Complex64::new(c[3], 0.0) 
        + &a4 * Complex64::new(c[5], 0.0);
    let u = a_s.dot(&u_inner);
    
    // V = c0*I + c2*A² + c4*A⁴ + c6*A⁶
    let v = &eye * Complex64::new(c[0], 0.0) 
        + &a2 * Complex64::new(c[2], 0.0) 
        + &a4 * Complex64::new(c[4], 0.0)
        + &a6 * Complex64::new(c[6], 0.0);
    
    // exp(A) ≈ (V - U)⁻¹(V + U)
    let v_minus_u = &v - &u;
    let v_plus_u = &v + &u;
    
    // Solve (V - U) * X = (V + U) using simple iteration
    let mut result = solve_linear_system(&v_minus_u, &v_plus_u);
    
    // Square s times
    for _ in 0..s {
        result = result.dot(&result);
    }
    
    result
}

/// Simple linear system solver for small matrices
fn solve_linear_system(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    let n = a.nrows();
    
    // LU decomposition with partial pivoting
    let mut lu = a.clone();
    let mut perm: Vec<usize> = (0..n).collect();
    
    for k in 0..n {
        // Find pivot
        let mut max_val = lu[[k, k]].norm();
        let mut max_row = k;
        for i in (k + 1)..n {
            if lu[[i, k]].norm() > max_val {
                max_val = lu[[i, k]].norm();
                max_row = i;
            }
        }
        
        // Swap rows
        if max_row != k {
            perm.swap(k, max_row);
            for j in 0..n {
                let tmp = lu[[k, j]];
                lu[[k, j]] = lu[[max_row, j]];
                lu[[max_row, j]] = tmp;
            }
        }
        
        // Eliminate
        if lu[[k, k]].norm() > 1e-15 {
            for i in (k + 1)..n {
                lu[[i, k]] = lu[[i, k]] / lu[[k, k]];
                for j in (k + 1)..n {
                    lu[[i, j]] = lu[[i, j]] - lu[[i, k]] * lu[[k, j]];
                }
            }
        }
    }
    
    // Solve for each column of b
    let mut x = Array2::<Complex64>::zeros((n, n));
    
    for col in 0..n {
        // Apply permutation to b column
        let mut y = Array1::<Complex64>::zeros(n);
        for i in 0..n {
            y[i] = b[[perm[i], col]];
        }
        
        // Forward substitution (L * z = y)
        for i in 0..n {
            for j in 0..i {
                y[i] = y[i] - lu[[i, j]] * y[j];
            }
        }
        
        // Back substitution (U * x = z)
        for i in (0..n).rev() {
            for j in (i + 1)..n {
                y[i] = y[i] - lu[[i, j]] * x[[j, col]];
            }
            if lu[[i, i]].norm() > 1e-15 {
                x[[i, col]] = y[i] / lu[[i, i]];
            }
        }
    }
    
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use sprs::TriMat;
    
    #[test]
    fn test_krylov_identity() {
        // exp(-i*0*t) = I
        let n = 10;
        let mut tri = TriMat::new((n, n));
        let h = tri.to_csr();
        
        let psi: Array1<Complex64> = (0..n)
            .map(|i| Complex64::new(if i == 0 { 1.0 } else { 0.0 }, 0.0))
            .collect();
        
        let prop = KrylovPropagator::new(20, 1e-12);
        let result = prop.propagate_sparse(&h, &psi, 1.0);
        
        // Should be unchanged
        for i in 0..n {
            let expected = if i == 0 { 1.0 } else { 0.0 };
            assert!((result[i].re - expected).abs() < 1e-10);
            assert!(result[i].im.abs() < 1e-10);
        }
    }
    
    #[test]
    fn test_krylov_diagonal() {
        // exp(-i*diag(ω)*t)|n⟩ = exp(-iωₙt)|n⟩
        let n = 5;
        let mut tri = TriMat::new((n, n));
        for i in 0..n {
            tri.add_triplet(i, i, Complex64::new(i as f64, 0.0));
        }
        let h = tri.to_csr();
        
        // Start in |2⟩
        let mut psi = Array1::<Complex64>::zeros(n);
        psi[2] = Complex64::new(1.0, 0.0);
        
        let prop = KrylovPropagator::new(20, 1e-12);
        let t = 0.5;
        let result = prop.propagate_sparse(&h, &psi, t);
        
        // Should be exp(-i*2*0.5)|2⟩ = exp(-i)|2⟩
        let expected_phase = Complex64::new(0.0, -2.0 * t).exp();
        
        assert!((result[2] - expected_phase).norm() < 1e-10);
        for i in 0..n {
            if i != 2 {
                assert!(result[i].norm() < 1e-10);
            }
        }
    }
}
