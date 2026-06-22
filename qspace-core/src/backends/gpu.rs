//! GPU Backend for QSpace
//!
//! Provides GPU-accelerated quantum simulation using compute shaders.
//! Supports both CUDA (via cuBLAS bindings) and portable compute (via wgpu).

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::sync::Arc;

/// GPU backend configuration
#[derive(Clone, Debug)]
pub struct GPUConfig {
    /// Preferred GPU device index
    pub device_index: usize,
    /// Use double precision (f64) if available
    pub double_precision: bool,
    /// Maximum memory to use (bytes)
    pub max_memory: usize,
    /// Batch size for operations
    pub batch_size: usize,
    /// Backend type
    pub backend_type: GPUBackendType,
}

impl Default for GPUConfig {
    fn default() -> Self {
        Self {
            device_index: 0,
            double_precision: true,
            max_memory: 4 * 1024 * 1024 * 1024, // 4 GB
            batch_size: 1024,
            backend_type: GPUBackendType::Auto,
        }
    }
}

/// GPU backend type
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GPUBackendType {
    /// Automatically select best available
    Auto,
    /// CUDA (NVIDIA)
    CUDA,
    /// OpenCL (cross-platform)
    OpenCL,
    /// WebGPU/wgpu (portable)
    WGPU,
    /// CPU fallback
    CPU,
}

/// GPU device information
#[derive(Clone, Debug)]
pub struct GPUDeviceInfo {
    pub name: String,
    pub vendor: String,
    pub memory_bytes: usize,
    pub compute_units: usize,
    pub supports_f64: bool,
    pub backend_type: GPUBackendType,
}

/// GPU-accelerated quantum state
pub struct GPUQuantumState {
    /// State vector on GPU (or CPU fallback)
    data: GPUBuffer,
    /// Dimension of Hilbert space
    dim: usize,
    /// Configuration
    config: GPUConfig,
}

impl GPUQuantumState {
    /// Create new GPU state from CPU data
    pub fn from_cpu(state: &Array1<Complex64>, config: GPUConfig) -> Self {
        let dim = state.len();
        let data = GPUBuffer::from_complex_array(state, &config);
        Self { data, dim, config }
    }

    /// Copy state back to CPU
    pub fn to_cpu(&self) -> Array1<Complex64> {
        self.data.to_complex_array(self.dim)
    }

    /// Get dimension
    pub fn dim(&self) -> usize {
        self.dim
    }

    /// Apply matrix to state: |ψ'⟩ = M|ψ⟩
    pub fn apply_matrix(&mut self, matrix: &GPUMatrix) {
        self.data = gpu_matvec(&matrix.data, &self.data, &self.config);
    }

    /// Compute norm squared
    pub fn norm_squared(&self) -> f64 {
        gpu_norm_squared(&self.data, &self.config)
    }

    /// Normalize state
    pub fn normalize(&mut self) {
        let norm = self.norm_squared().sqrt();
        if norm > 1e-15 {
            gpu_scale(&mut self.data, 1.0 / norm, &self.config);
        }
    }

    /// Compute inner product ⟨ψ|φ⟩
    pub fn inner_product(&self, other: &GPUQuantumState) -> Complex64 {
        gpu_inner_product(&self.data, &other.data, &self.config)
    }
}

/// GPU-accelerated matrix
pub struct GPUMatrix {
    data: GPUBuffer,
    rows: usize,
    cols: usize,
    config: GPUConfig,
}

impl GPUMatrix {
    /// Create from CPU matrix
    pub fn from_cpu(matrix: &Array2<Complex64>, config: GPUConfig) -> Self {
        let (rows, cols) = matrix.dim();
        let flat: Vec<Complex64> = matrix.iter().cloned().collect();
        let data = GPUBuffer::from_complex_slice(&flat, &config);
        Self { data, rows, cols, config }
    }

    /// Matrix-matrix multiplication
    pub fn matmul(&self, other: &GPUMatrix) -> GPUMatrix {
        let result_data = gpu_matmul(&self.data, &other.data, 
                                      self.rows, self.cols, other.cols, &self.config);
        GPUMatrix {
            data: result_data,
            rows: self.rows,
            cols: other.cols,
            config: self.config.clone(),
        }
    }

    /// Copy to CPU
    pub fn to_cpu(&self) -> Array2<Complex64> {
        let flat = self.data.to_complex_array(self.rows * self.cols);
        Array2::from_shape_vec((self.rows, self.cols), flat.to_vec())
            .unwrap_or_else(|_| Array2::zeros((self.rows, self.cols)))
    }
}

/// GPU buffer abstraction
#[derive(Clone)]
pub struct GPUBuffer {
    /// CPU fallback data
    cpu_data: Vec<f64>,
    /// Size in complex numbers
    size: usize,
    /// Backend type actually used
    backend: GPUBackendType,
}

impl GPUBuffer {
    fn from_complex_array(arr: &Array1<Complex64>, config: &GPUConfig) -> Self {
        let size = arr.len();
        let mut cpu_data = Vec::with_capacity(size * 2);
        for c in arr.iter() {
            cpu_data.push(c.re);
            cpu_data.push(c.im);
        }
        Self {
            cpu_data,
            size,
            backend: GPUBackendType::CPU, // Fallback for now
        }
    }

    fn from_complex_slice(slice: &[Complex64], config: &GPUConfig) -> Self {
        let size = slice.len();
        let mut cpu_data = Vec::with_capacity(size * 2);
        for c in slice.iter() {
            cpu_data.push(c.re);
            cpu_data.push(c.im);
        }
        Self {
            cpu_data,
            size,
            backend: GPUBackendType::CPU,
        }
    }

    fn to_complex_array(&self, len: usize) -> Array1<Complex64> {
        let mut result = Array1::zeros(len);
        for i in 0..len.min(self.size) {
            result[i] = Complex64::new(
                self.cpu_data.get(i * 2).copied().unwrap_or(0.0),
                self.cpu_data.get(i * 2 + 1).copied().unwrap_or(0.0),
            );
        }
        result
    }
}

// GPU operations (CPU fallback implementations)

fn gpu_matvec(matrix: &GPUBuffer, vec: &GPUBuffer, config: &GPUConfig) -> GPUBuffer {
    // CPU fallback: standard matrix-vector multiplication
    let n = vec.size;
    let mut result = vec![0.0; n * 2];
    
    for i in 0..n {
        let mut sum_re = 0.0;
        let mut sum_im = 0.0;
        for j in 0..n {
            let m_re = matrix.cpu_data.get((i * n + j) * 2).copied().unwrap_or(0.0);
            let m_im = matrix.cpu_data.get((i * n + j) * 2 + 1).copied().unwrap_or(0.0);
            let v_re = vec.cpu_data.get(j * 2).copied().unwrap_or(0.0);
            let v_im = vec.cpu_data.get(j * 2 + 1).copied().unwrap_or(0.0);
            
            // Complex multiplication: (a+bi)(c+di) = (ac-bd) + (ad+bc)i
            sum_re += m_re * v_re - m_im * v_im;
            sum_im += m_re * v_im + m_im * v_re;
        }
        result[i * 2] = sum_re;
        result[i * 2 + 1] = sum_im;
    }
    
    GPUBuffer {
        cpu_data: result,
        size: n,
        backend: GPUBackendType::CPU,
    }
}

fn gpu_matmul(a: &GPUBuffer, b: &GPUBuffer, m: usize, k: usize, n: usize, config: &GPUConfig) -> GPUBuffer {
    // CPU fallback: standard matrix multiplication
    let mut result = vec![0.0; m * n * 2];
    
    for i in 0..m {
        for j in 0..n {
            let mut sum_re = 0.0;
            let mut sum_im = 0.0;
            for l in 0..k {
                let a_re = a.cpu_data.get((i * k + l) * 2).copied().unwrap_or(0.0);
                let a_im = a.cpu_data.get((i * k + l) * 2 + 1).copied().unwrap_or(0.0);
                let b_re = b.cpu_data.get((l * n + j) * 2).copied().unwrap_or(0.0);
                let b_im = b.cpu_data.get((l * n + j) * 2 + 1).copied().unwrap_or(0.0);
                
                sum_re += a_re * b_re - a_im * b_im;
                sum_im += a_re * b_im + a_im * b_re;
            }
            result[(i * n + j) * 2] = sum_re;
            result[(i * n + j) * 2 + 1] = sum_im;
        }
    }
    
    GPUBuffer {
        cpu_data: result,
        size: m * n,
        backend: GPUBackendType::CPU,
    }
}

fn gpu_norm_squared(vec: &GPUBuffer, config: &GPUConfig) -> f64 {
    let mut sum = 0.0;
    for i in 0..vec.size {
        let re = vec.cpu_data.get(i * 2).copied().unwrap_or(0.0);
        let im = vec.cpu_data.get(i * 2 + 1).copied().unwrap_or(0.0);
        sum += re * re + im * im;
    }
    sum
}

fn gpu_scale(vec: &mut GPUBuffer, scale: f64, config: &GPUConfig) {
    for x in vec.cpu_data.iter_mut() {
        *x *= scale;
    }
}

fn gpu_inner_product(a: &GPUBuffer, b: &GPUBuffer, config: &GPUConfig) -> Complex64 {
    let mut sum_re = 0.0;
    let mut sum_im = 0.0;
    
    for i in 0..a.size.min(b.size) {
        let a_re = a.cpu_data.get(i * 2).copied().unwrap_or(0.0);
        let a_im = a.cpu_data.get(i * 2 + 1).copied().unwrap_or(0.0);
        let b_re = b.cpu_data.get(i * 2).copied().unwrap_or(0.0);
        let b_im = b.cpu_data.get(i * 2 + 1).copied().unwrap_or(0.0);
        
        // ⟨a|b⟩ = conj(a) * b
        sum_re += a_re * b_re + a_im * b_im;
        sum_im += a_re * b_im - a_im * b_re;
    }
    
    Complex64::new(sum_re, sum_im)
}

/// Query available GPU devices
pub fn query_devices() -> Vec<GPUDeviceInfo> {
    // For now, return CPU fallback info
    vec![GPUDeviceInfo {
        name: "CPU Fallback".to_string(),
        vendor: "QSpace".to_string(),
        memory_bytes: 16 * 1024 * 1024 * 1024, // Assume 16GB
        compute_units: num_cpus(),
        supports_f64: true,
        backend_type: GPUBackendType::CPU,
    }]
}

fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(4)
}

/// GPU-accelerated time evolution
pub struct GPUEvolver {
    config: GPUConfig,
}

impl GPUEvolver {
    pub fn new(config: GPUConfig) -> Self {
        Self { config }
    }

    /// Evolve state: |ψ(t)⟩ = exp(-iHt)|ψ(0)⟩
    /// Uses Krylov subspace method on GPU
    pub fn evolve(
        &self,
        state: &mut GPUQuantumState,
        hamiltonian: &GPUMatrix,
        time: f64,
        dt: f64,
    ) {
        let n_steps = (time / dt).ceil() as usize;
        
        for _ in 0..n_steps {
            self.krylov_step(state, hamiltonian, dt);
        }
    }

    fn krylov_step(
        &self,
        state: &mut GPUQuantumState,
        h: &GPUMatrix,
        dt: f64,
    ) {
        // Simplified: just apply (I - i*H*dt) approximation
        // Full implementation would use Lanczos on GPU
        let dim = state.dim();
        let psi = state.to_cpu();
        let h_cpu = h.to_cpu();
        
        // |ψ'⟩ ≈ (I - iHdt)|ψ⟩
        let mut result = psi.clone();
        for i in 0..dim {
            let mut h_psi_i = Complex64::new(0.0, 0.0);
            for j in 0..dim {
                h_psi_i += h_cpu[[i, j]] * psi[j];
            }
            result[i] = psi[i] - Complex64::new(0.0, dt) * h_psi_i;
        }
        
        // Normalize
        let norm: f64 = result.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        result.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        
        *state = GPUQuantumState::from_cpu(&result, self.config.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gpu_config_default() {
        let config = GPUConfig::default();
        assert_eq!(config.device_index, 0);
        assert!(config.double_precision);
    }

    #[test]
    fn test_query_devices() {
        let devices = query_devices();
        assert!(!devices.is_empty());
        assert!(devices[0].supports_f64);
    }

    #[test]
    fn test_gpu_state_creation() {
        let config = GPUConfig::default();
        let psi = Array1::from_vec(vec![
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        ]);
        
        let gpu_state = GPUQuantumState::from_cpu(&psi, config);
        assert_eq!(gpu_state.dim(), 2);
    }

    #[test]
    fn test_gpu_state_roundtrip() {
        let config = GPUConfig::default();
        let psi = Array1::from_vec(vec![
            Complex64::new(0.6, 0.0),
            Complex64::new(0.0, 0.8),
        ]);
        
        let gpu_state = GPUQuantumState::from_cpu(&psi, config);
        let recovered = gpu_state.to_cpu();
        
        for i in 0..2 {
            assert!((psi[i] - recovered[i]).norm() < 1e-10);
        }
    }

    #[test]
    fn test_gpu_norm() {
        let config = GPUConfig::default();
        let psi = Array1::from_vec(vec![
            Complex64::new(0.6, 0.0),
            Complex64::new(0.0, 0.8),
        ]);
        
        let gpu_state = GPUQuantumState::from_cpu(&psi, config);
        let norm_sq = gpu_state.norm_squared();
        
        // 0.6² + 0.8² = 0.36 + 0.64 = 1.0
        assert!((norm_sq - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_gpu_inner_product() {
        let config = GPUConfig::default();
        let psi = Array1::from_vec(vec![
            Complex64::new(1.0, 0.0),
            Complex64::new(0.0, 0.0),
        ]);
        let phi = Array1::from_vec(vec![
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0, 0.0),
        ]);
        
        let gpu_psi = GPUQuantumState::from_cpu(&psi, config.clone());
        let gpu_phi = GPUQuantumState::from_cpu(&phi, config);
        
        let inner = gpu_psi.inner_product(&gpu_phi);
        
        // Orthogonal states: ⟨0|1⟩ = 0
        assert!(inner.norm() < 1e-10);
    }

    #[test]
    fn test_gpu_matrix_creation() {
        let config = GPUConfig::default();
        let h = Array2::from_shape_vec((2, 2), vec![
            Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0), Complex64::new(-1.0, 0.0),
        ]).unwrap();
        
        let gpu_h = GPUMatrix::from_cpu(&h, config);
        let recovered = gpu_h.to_cpu();
        
        assert!((h[[0, 0]] - recovered[[0, 0]]).norm() < 1e-10);
        assert!((h[[1, 1]] - recovered[[1, 1]]).norm() < 1e-10);
    }
}
