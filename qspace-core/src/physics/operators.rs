//! Quantum operators

use ndarray::Array2;
use num_complex::Complex64;

/// Create annihilation operator for dimension d
pub fn annihilation(d: usize) -> Array2<Complex64> {
    let mut a = Array2::zeros((d, d));
    for n in 1..d {
        a[[n - 1, n]] = Complex64::new((n as f64).sqrt(), 0.0);
    }
    a
}

/// Create creation operator for dimension d
pub fn creation(d: usize) -> Array2<Complex64> {
    annihilation(d).t().to_owned()
}

/// Create number operator for dimension d
pub fn number(d: usize) -> Array2<Complex64> {
    let mut n_op = Array2::zeros((d, d));
    for n in 0..d {
        n_op[[n, n]] = Complex64::new(n as f64, 0.0);
    }
    n_op
}

/// Pauli X matrix
pub fn sigma_x() -> Array2<Complex64> {
    Array2::from_shape_vec(
        (2, 2),
        vec![
            Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0),
            Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
        ],
    ).unwrap()
}

/// Pauli Y matrix
pub fn sigma_y() -> Array2<Complex64> {
    Array2::from_shape_vec(
        (2, 2),
        vec![
            Complex64::new(0.0, 0.0), Complex64::new(0.0, -1.0),
            Complex64::new(0.0, 1.0), Complex64::new(0.0, 0.0),
        ],
    ).unwrap()
}

/// Pauli Z matrix
pub fn sigma_z() -> Array2<Complex64> {
    Array2::from_shape_vec(
        (2, 2),
        vec![
            Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0),
        ],
    ).unwrap()
}

/// Sigma minus (lowering operator)
pub fn sigma_minus() -> Array2<Complex64> {
    Array2::from_shape_vec(
        (2, 2),
        vec![
            Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0),
            Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
        ],
    ).unwrap()
}

/// Sigma plus (raising operator)
pub fn sigma_plus() -> Array2<Complex64> {
    sigma_minus().t().to_owned()
}
