//! Parallel computation utilities using Rayon
//!
//! Provides parallelized versions of common quantum simulation operations.

use ndarray::Array2;
use num_complex::Complex64;
use rayon::prelude::*;

/// Parallel matrix-matrix multiplication for complex matrices
/// Uses Rayon to parallelize over rows
pub fn parallel_matmul(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    let (m, k) = (a.nrows(), a.ncols());
    let n = b.ncols();
    
    // For small matrices, use sequential multiplication
    if m * n < 1000 {
        return a.dot(b);
    }
    
    // Parallel over rows
    let result_data: Vec<Complex64> = (0..m)
        .into_par_iter()
        .flat_map(|i| {
            let row_a = a.row(i);
            (0..n).map(move |j| {
                let col_b = b.column(j);
                row_a.iter()
                    .zip(col_b.iter())
                    .map(|(&a_ik, &b_kj)| a_ik * b_kj)
                    .sum()
            }).collect::<Vec<_>>()
        })
        .collect();
    
    Array2::from_shape_vec((m, n), result_data).unwrap()
}

/// Parallel trace computation
pub fn parallel_trace(a: &Array2<Complex64>) -> Complex64 {
    let n = a.nrows().min(a.ncols());
    
    if n < 100 {
        return (0..n).map(|i| a[[i, i]]).sum();
    }
    
    (0..n).into_par_iter().map(|i| a[[i, i]]).sum()
}

/// Parallel Frobenius norm squared
pub fn parallel_norm_sq(a: &Array2<Complex64>) -> f64 {
    let (m, n) = (a.nrows(), a.ncols());
    
    if m * n < 1000 {
        return a.iter().map(|x| x.norm_sqr()).sum();
    }
    
    a.as_slice()
        .unwrap()
        .par_iter()
        .map(|x| x.norm_sqr())
        .sum()
}

/// Parallel element-wise operation
pub fn parallel_map<F>(a: &Array2<Complex64>, f: F) -> Array2<Complex64>
where
    F: Fn(Complex64) -> Complex64 + Sync + Send,
{
    let (m, n) = (a.nrows(), a.ncols());
    
    if m * n < 1000 {
        return a.mapv(&f);
    }
    
    let result_data: Vec<Complex64> = a.as_slice()
        .unwrap()
        .par_iter()
        .map(|&x| f(x))
        .collect();
    
    Array2::from_shape_vec((m, n), result_data).unwrap()
}

/// Parallel commutator [A, B] = AB - BA
pub fn parallel_commutator(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    let ab = parallel_matmul(a, b);
    let ba = parallel_matmul(b, a);
    &ab - &ba
}

/// Parallel anticommutator {A, B} = AB + BA
pub fn parallel_anticommutator(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    let ab = parallel_matmul(a, b);
    let ba = parallel_matmul(b, a);
    &ab + &ba
}

/// Parallel Lindblad derivative computation
/// dρ/dt = -i[H, ρ] + Σ γ(LρL† - ½{L†L, ρ})
pub fn parallel_lindblad_derivative(
    h: &Array2<Complex64>,
    rho: &Array2<Complex64>,
    lindblad_ops: &[(Array2<Complex64>, f64)],
) -> Array2<Complex64> {
    let dim = rho.nrows();
    
    // Unitary part: -i[H, ρ]
    let comm = parallel_commutator(h, rho);
    let mut drho = comm.mapv(|x| -Complex64::i() * x);
    
    // Dissipative parts can be computed in parallel
    if !lindblad_ops.is_empty() {
        let dissipative_terms: Vec<Array2<Complex64>> = lindblad_ops
            .par_iter()
            .map(|(l, rate)| {
                let l_dag = l.t().mapv(|x| x.conj());
                let l_dag_l = parallel_matmul(&l_dag, l);
                
                // L ρ L†
                let l_rho = parallel_matmul(l, rho);
                let l_rho_l_dag = parallel_matmul(&l_rho, &l_dag);
                
                // -½ {L†L, ρ}
                let anticomm = parallel_anticommutator(&l_dag_l, rho);
                
                let half = Complex64::new(0.5, 0.0);
                let rate_c = Complex64::new(*rate, 0.0);
                
                (&l_rho_l_dag - &anticomm.mapv(|x| x * half)).mapv(|x| x * rate_c)
            })
            .collect();
        
        for term in dissipative_terms {
            drho = &drho + &term;
        }
    }
    
    drho
}

/// Parallel expectation value computation
/// Tr(O ρ) where O is an observable operator
pub fn parallel_expectation(op: &Array2<Complex64>, rho: &Array2<Complex64>) -> Complex64 {
    let op_rho = parallel_matmul(op, rho);
    parallel_trace(&op_rho)
}

/// Parallel partial trace over specified subsystems
/// Traces out all modes except the one specified
pub fn parallel_partial_trace(
    rho: &Array2<Complex64>,
    mode_dims: &[usize],
    keep_mode: usize,
) -> Array2<Complex64> {
    let keep_dim = mode_dims[keep_mode];
    let total_dim: usize = mode_dims.iter().product();
    
    // For small systems, use sequential
    if total_dim < 100 {
        return sequential_partial_trace(rho, mode_dims, keep_mode);
    }
    
    // Parallel computation of reduced density matrix elements
    let result_data: Vec<Complex64> = (0..keep_dim)
        .into_par_iter()
        .flat_map(|ni| {
            (0..keep_dim).map(move |nj| {
                let mut sum = Complex64::new(0.0, 0.0);
                
                for flat_i in 0..total_dim {
                    for flat_j in 0..total_dim {
                        let multi_i = flat_to_multi(flat_i, mode_dims);
                        let multi_j = flat_to_multi(flat_j, mode_dims);
                        
                        // Check if this contributes to (ni, nj) element
                        if multi_i[keep_mode] != ni || multi_j[keep_mode] != nj {
                            continue;
                        }
                        
                        // Check if all other modes have same index (trace condition)
                        let mut same = true;
                        for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                            if k != keep_mode && mi != mj {
                                same = false;
                                break;
                            }
                        }
                        
                        if same {
                            sum += rho[[flat_i, flat_j]];
                        }
                    }
                }
                
                sum
            }).collect::<Vec<_>>()
        })
        .collect();
    
    Array2::from_shape_vec((keep_dim, keep_dim), result_data).unwrap()
}

fn sequential_partial_trace(
    rho: &Array2<Complex64>,
    mode_dims: &[usize],
    keep_mode: usize,
) -> Array2<Complex64> {
    let keep_dim = mode_dims[keep_mode];
    let total_dim: usize = mode_dims.iter().product();
    let mut rho_reduced = Array2::zeros((keep_dim, keep_dim));
    
    for flat_i in 0..total_dim {
        for flat_j in 0..total_dim {
            let multi_i = flat_to_multi(flat_i, mode_dims);
            let multi_j = flat_to_multi(flat_j, mode_dims);
            
            let mut same = true;
            for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                if k != keep_mode && mi != mj {
                    same = false;
                    break;
                }
            }
            
            if same {
                let ni = multi_i[keep_mode];
                let nj = multi_j[keep_mode];
                rho_reduced[[ni, nj]] += rho[[flat_i, flat_j]];
            }
        }
    }
    
    rho_reduced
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
    use ndarray::Array1;
    
    #[test]
    fn test_parallel_matmul_identity() {
        let n = 10;
        let diag_vec: Array1<Complex64> = Array1::from_elem(n, Complex64::new(1.0, 0.0));
        let eye = Array2::from_diag(&diag_vec);
        let a: Array2<Complex64> = Array2::from_shape_fn((n, n), |(i, j)| {
            Complex64::new((i * n + j) as f64, 0.0)
        });
        
        let result = parallel_matmul(&eye, &a);
        
        for i in 0..n {
            for j in 0..n {
                assert!((result[[i, j]] - a[[i, j]]).norm() < 1e-10);
            }
        }
    }
    
    #[test]
    fn test_parallel_trace() {
        let n = 100;
        let a: Array2<Complex64> = Array2::from_shape_fn((n, n), |(i, j)| {
            if i == j {
                Complex64::new(i as f64, 0.0)
            } else {
                Complex64::new(0.0, 0.0)
            }
        });
        
        let trace = parallel_trace(&a);
        let expected: f64 = (0..n).map(|i| i as f64).sum();
        
        assert!((trace.re - expected).abs() < 1e-10);
        assert!(trace.im.abs() < 1e-10);
    }
    
    #[test]
    fn test_parallel_commutator_hermitian() {
        // [A, A] = 0 for any matrix
        let n = 5;
        let a: Array2<Complex64> = Array2::from_shape_fn((n, n), |(i, j)| {
            Complex64::new((i + j) as f64, (i as f64 - j as f64))
        });
        
        let comm = parallel_commutator(&a, &a);
        
        for i in 0..n {
            for j in 0..n {
                assert!(comm[[i, j]].norm() < 1e-10);
            }
        }
    }
}
