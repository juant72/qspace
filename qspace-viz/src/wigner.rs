//! Wigner function calculation
//!
//! Computes the Wigner quasi-probability distribution for quantum states.

use ndarray::{Array2, Array1};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Calculator for Wigner functions
pub struct WignerCalculator {
    /// Grid size in each dimension
    grid_size: usize,
    /// Range in phase space [-range, range]
    range: f64,
    /// Precomputed x values
    x_grid: Array1<f64>,
    /// Precomputed p values  
    p_grid: Array1<f64>,
}

impl WignerCalculator {
    /// Create a new Wigner calculator
    pub fn new(grid_size: usize, range: f64) -> Self {
        let step = 2.0 * range / (grid_size - 1) as f64;
        
        let x_grid = Array1::from_iter(
            (0..grid_size).map(|i| -range + i as f64 * step)
        );
        let p_grid = x_grid.clone();
        
        Self {
            grid_size,
            range,
            x_grid,
            p_grid,
        }
    }
    
    /// Compute Wigner function from density matrix
    /// 
    /// W(x,p) = (1/π) ∫ ⟨x+y|ρ|x-y⟩ e^{2ipy} dy
    /// 
    /// For Fock basis: W(x,p) = Σ_{n,m} ρ_{nm} W_{nm}(x,p)
    pub fn compute(&self, rho: &Array2<Complex64>) -> WignerFunction {
        let dim = rho.nrows();
        let mut wigner = Array2::zeros((self.grid_size, self.grid_size));
        
        for (i, &x) in self.x_grid.iter().enumerate() {
            for (j, &p) in self.p_grid.iter().enumerate() {
                let w = self.wigner_point(rho, x, p, dim);
                wigner[[i, j]] = w;
            }
        }
        
        WignerFunction {
            data: wigner,
            x_range: (-self.range, self.range),
            p_range: (-self.range, self.range),
            grid_size: self.grid_size,
        }
    }
    
    /// Compute Wigner function at a single point
    fn wigner_point(&self, rho: &Array2<Complex64>, x: f64, p: f64, dim: usize) -> f64 {
        let alpha = Complex64::new(x, p) / 2.0_f64.sqrt();
        let alpha_sq = alpha.norm_sqr();
        
        let mut w = 0.0;
        
        for n in 0..dim {
            for m in 0..dim {
                let rho_nm = rho[[n, m]];
                if rho_nm.norm() < 1e-15 {
                    continue;
                }
                
                let w_nm = self.wigner_matrix_element(n, m, alpha, alpha_sq);
                w += (rho_nm * w_nm).re;
            }
        }
        
        w
    }
    
    /// Compute Wigner function matrix element W_{nm}(α)
    fn wigner_matrix_element(&self, n: usize, m: usize, alpha: Complex64, alpha_sq: f64) -> Complex64 {
        let (n_big, n_small) = if n >= m { (n, m) } else { (m, n) };
        let k = n_big - n_small;
        
        // Prefactor: (2/π) (-1)^n_small exp(-2|α|²) √(n_small!/n_big!)
        let sign = if n_small % 2 == 0 { 1.0 } else { -1.0 };
        let exp_factor = (-2.0 * alpha_sq).exp();
        let sqrt_ratio = (factorial(n_small) as f64 / factorial(n_big) as f64).sqrt();
        
        // (2α)^k or (2α*)^k
        let two_alpha = if n >= m {
            Complex64::new(2.0, 0.0) * alpha.conj()
        } else {
            Complex64::new(2.0, 0.0) * alpha
        };
        let alpha_power = two_alpha.powi(k as i32);
        
        // Associated Laguerre polynomial L_n_small^k(4|α|²)
        let laguerre = associated_laguerre(n_small, k, 4.0 * alpha_sq);
        
        let prefactor = (2.0 / PI) * sign * exp_factor * sqrt_ratio;
        
        Complex64::new(prefactor, 0.0) * alpha_power * laguerre
    }
    
    /// Get grid coordinates
    pub fn grid(&self) -> (&Array1<f64>, &Array1<f64>) {
        (&self.x_grid, &self.p_grid)
    }
}

/// Computed Wigner function
#[derive(Debug, Clone)]
pub struct WignerFunction {
    /// Wigner function values W(x,p)
    pub data: Array2<f64>,
    /// X range (min, max)
    pub x_range: (f64, f64),
    /// P range (min, max)
    pub p_range: (f64, f64),
    /// Grid size
    pub grid_size: usize,
}

impl WignerFunction {
    /// Get minimum value
    pub fn min(&self) -> f64 {
        self.data.iter().cloned().fold(f64::INFINITY, f64::min)
    }
    
    /// Get maximum value
    pub fn max(&self) -> f64 {
        self.data.iter().cloned().fold(f64::NEG_INFINITY, f64::max)
    }
    
    /// Check if state is non-classical (has negative regions)
    pub fn is_nonclassical(&self) -> bool {
        self.min() < -1e-10
    }
    
    /// Get negativity (integral of negative part)
    pub fn negativity(&self) -> f64 {
        let dx = (self.x_range.1 - self.x_range.0) / (self.grid_size - 1) as f64;
        let dp = (self.p_range.1 - self.p_range.0) / (self.grid_size - 1) as f64;
        
        self.data.iter()
            .filter(|&&w| w < 0.0)
            .map(|&w| -w * dx * dp)
            .sum()
    }
    
    /// Convert to JSON-serializable format
    pub fn to_json(&self) -> serde_json::Value {
        let data: Vec<Vec<f64>> = (0..self.grid_size)
            .map(|i| {
                (0..self.grid_size)
                    .map(|j| self.data[[i, j]])
                    .collect()
            })
            .collect();
        
        serde_json::json!({
            "data": data,
            "x_range": [self.x_range.0, self.x_range.1],
            "p_range": [self.p_range.0, self.p_range.1],
            "grid_size": self.grid_size,
            "min": self.min(),
            "max": self.max(),
            "is_nonclassical": self.is_nonclassical(),
            "negativity": self.negativity()
        })
    }
}

/// Compute associated Laguerre polynomial L_n^k(x)
fn associated_laguerre(n: usize, k: usize, x: f64) -> f64 {
    if n == 0 {
        return 1.0;
    }
    if n == 1 {
        return 1.0 + k as f64 - x;
    }
    
    let mut l_prev = 1.0;
    let mut l_curr = 1.0 + k as f64 - x;
    
    for i in 1..n {
        let l_next = ((2.0 * i as f64 + 1.0 + k as f64 - x) * l_curr 
                     - (i as f64 + k as f64) * l_prev) / (i as f64 + 1.0);
        l_prev = l_curr;
        l_curr = l_next;
    }
    
    l_curr
}

/// Compute factorial
fn factorial(n: usize) -> u64 {
    match n {
        0 | 1 => 1,
        _ => (2..=n as u64).product(),
    }
}

/// Predefined Wigner functions for common states
pub mod states {
    use super::*;
    
    /// Wigner function for vacuum state |0⟩
    pub fn vacuum(x: f64, p: f64) -> f64 {
        (2.0 / PI) * (-2.0 * (x * x + p * p)).exp()
    }
    
    /// Wigner function for coherent state |α⟩
    pub fn coherent(x: f64, p: f64, alpha: Complex64) -> f64 {
        let x0 = alpha.re * 2.0_f64.sqrt();
        let p0 = alpha.im * 2.0_f64.sqrt();
        (2.0 / PI) * (-2.0 * ((x - x0).powi(2) + (p - p0).powi(2))).exp()
    }
    
    /// Wigner function for Fock state |n⟩
    pub fn fock(x: f64, p: f64, n: usize) -> f64 {
        let r_sq = 2.0 * (x * x + p * p);
        let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
        let laguerre = associated_laguerre(n, 0, 2.0 * r_sq);
        
        (2.0 / PI) * sign * (-r_sq).exp() * laguerre
    }
    
    /// Wigner function for cat state (|α⟩ + |-α⟩)/√2
    pub fn cat(x: f64, p: f64, alpha: f64) -> f64 {
        let x0 = alpha * 2.0_f64.sqrt();
        
        // Two Gaussian peaks
        let g_plus = (-2.0 * ((x - x0).powi(2) + p * p)).exp();
        let g_minus = (-2.0 * ((x + x0).powi(2) + p * p)).exp();
        
        // Interference fringes
        let interference = 2.0 * (-2.0 * (x * x + p * p)).exp() * (4.0 * x0 * p).cos();
        
        (1.0 / PI) * (g_plus + g_minus + interference) / (1.0 + (-2.0 * alpha * alpha).exp())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_vacuum_wigner() {
        let calc = WignerCalculator::new(51, 4.0);
        
        // Vacuum density matrix
        let mut rho = Array2::zeros((5, 5));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let wigner = calc.compute(&rho);
        
        // Vacuum Wigner should be positive everywhere
        assert!(wigner.min() >= -1e-10);
        
        // Maximum at origin
        let center = wigner.grid_size / 2;
        let w_origin = wigner.data[[center, center]];
        assert!(w_origin > 0.5); // Should be close to 2/π ≈ 0.637
    }
    
    #[test]
    fn test_fock1_wigner() {
        let calc = WignerCalculator::new(51, 4.0);
        
        // |1⟩ density matrix
        let mut rho = Array2::zeros((5, 5));
        rho[[1, 1]] = Complex64::new(1.0, 0.0);
        
        let wigner = calc.compute(&rho);
        
        // Fock |1⟩ should have negative region at origin
        assert!(wigner.is_nonclassical());
        
        let center = wigner.grid_size / 2;
        let w_origin = wigner.data[[center, center]];
        assert!(w_origin < 0.0); // Negative at origin for |1⟩
    }
}
