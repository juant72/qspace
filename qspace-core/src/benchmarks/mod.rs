//! Benchmark Suite for QSpace
//!
//! Provides standardized benchmarks against analytically solvable models
//! to validate numerical accuracy and performance.

pub mod scientific;

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::f64::consts::PI;
use std::time::Instant;

pub use scientific::{
    ScientificBenchmarkResult, 
    JaynesCummingsBenchmark as JCBenchmarkScientific, 
    IsingBenchmark as IsingBenchmarkScientific,
    HeisenbergBenchmark, 
    run_all_benchmarks as run_scientific_benchmarks, 
    generate_latex_table,
};

/// Result of a benchmark run
#[derive(Clone, Debug)]
pub struct BenchmarkResult {
    pub name: String,
    pub passed: bool,
    pub max_error: f64,
    pub mean_error: f64,
    pub tolerance: f64,
    pub runtime_ms: f64,
    pub details: String,
}

impl BenchmarkResult {
    pub fn summary(&self) -> String {
        format!(
            "{}: {} (max_err={:.2e}, mean_err={:.2e}, tol={:.2e}, time={:.1}ms)",
            self.name,
            if self.passed { "PASS" } else { "FAIL" },
            self.max_error,
            self.mean_error,
            self.tolerance,
            self.runtime_ms
        )
    }
}

/// Jaynes-Cummings model benchmark
/// 
/// Tests the interaction between a two-level atom and a single-mode cavity field.
/// Analytical solution exists for vacuum Rabi oscillations.
pub struct JaynesCummingsBenchmark {
    /// Coupling strength g
    pub coupling: f64,
    /// Detuning Δ = ω_a - ω_c
    pub detuning: f64,
    /// Number of Fock states for cavity
    pub n_fock: usize,
    /// Time points for comparison
    pub times: Vec<f64>,
    /// Tolerance for comparison
    pub tolerance: f64,
}

impl Default for JaynesCummingsBenchmark {
    fn default() -> Self {
        Self {
            coupling: 1.0,
            detuning: 0.0,
            n_fock: 10,
            times: (0..100).map(|i| i as f64 * 0.1).collect(),
            tolerance: 1e-6,
        }
    }
}

impl JaynesCummingsBenchmark {
    /// Analytical solution for excited state population
    /// Starting from |e,0⟩ (atom excited, cavity vacuum)
    pub fn analytical_excited_population(&self, t: f64, n: usize) -> f64 {
        // Generalized Rabi frequency for n photons
        let omega_n = self.generalized_rabi_frequency(n);
        
        if n == 0 {
            // For |e,0⟩ initial state
            let delta = self.detuning;
            let g = self.coupling;
            let omega = (delta * delta + 4.0 * g * g).sqrt();
            
            // P_e(t) = 1 - (4g²/Ω²) sin²(Ωt/2)
            let sin_term = (omega * t / 2.0).sin();
            1.0 - (4.0 * g * g / (omega * omega)) * sin_term * sin_term
        } else {
            // For |e,n⟩ initial state
            let sin_term = (omega_n * t / 2.0).sin();
            let cos_term = (omega_n * t / 2.0).cos();
            let delta = self.detuning;
            
            cos_term * cos_term + (delta / omega_n).powi(2) * sin_term * sin_term
        }
    }

    /// Generalized Rabi frequency Ω_n = √(Δ² + 4g²(n+1))
    fn generalized_rabi_frequency(&self, n: usize) -> f64 {
        let delta_sq = self.detuning * self.detuning;
        let coupling_sq = 4.0 * self.coupling * self.coupling * (n + 1) as f64;
        (delta_sq + coupling_sq).sqrt()
    }

    /// Build the Jaynes-Cummings Hamiltonian
    pub fn build_hamiltonian(&self) -> Array2<Complex64> {
        let dim = 2 * self.n_fock; // 2 atomic states × n_fock cavity states
        let mut h = Array2::zeros((dim, dim));
        
        let g = self.coupling;
        let delta = self.detuning;
        
        // Basis: |g,0⟩, |g,1⟩, ..., |g,n-1⟩, |e,0⟩, |e,1⟩, ..., |e,n-1⟩
        // Reorder to: |g,0⟩, |e,0⟩, |g,1⟩, |e,1⟩, ...
        
        for n in 0..self.n_fock {
            let idx_g = 2 * n;     // |g,n⟩
            let idx_e = 2 * n + 1; // |e,n⟩
            
            // Diagonal: cavity energy (ω_c = 0 in rotating frame)
            // Atomic energy: Δ/2 for |e⟩, -Δ/2 for |g⟩
            h[[idx_g, idx_g]] = Complex64::new(-delta / 2.0 + n as f64, 0.0);
            h[[idx_e, idx_e]] = Complex64::new(delta / 2.0 + n as f64, 0.0);
            
            // Coupling: g(σ⁺a + σ⁻a†)
            // σ⁺a: |e,n-1⟩ → |g,n⟩ with strength g√n
            // σ⁻a†: |g,n⟩ → |e,n-1⟩ with strength g√n
            if n > 0 {
                let coupling_strength = g * (n as f64).sqrt();
                let idx_e_prev = 2 * (n - 1) + 1; // |e,n-1⟩
                
                h[[idx_g, idx_e_prev]] = Complex64::new(coupling_strength, 0.0);
                h[[idx_e_prev, idx_g]] = Complex64::new(coupling_strength, 0.0);
            }
        }
        
        h
    }

    /// Run the benchmark
    pub fn run<F>(&self, evolve_fn: F) -> BenchmarkResult
    where
        F: Fn(&Array2<Complex64>, &Array1<Complex64>, f64) -> Array1<Complex64>,
    {
        let start = Instant::now();
        
        let h = self.build_hamiltonian();
        let dim = 2 * self.n_fock;
        
        // Initial state: |e,0⟩
        let mut psi0 = Array1::zeros(dim);
        psi0[1] = Complex64::new(1.0, 0.0); // |e,0⟩ is at index 1
        
        let mut errors = Vec::new();
        let mut details = String::new();
        
        for &t in &self.times {
            let psi_t = evolve_fn(&h, &psi0, t);
            
            // Compute excited state population
            let p_excited: f64 = (0..self.n_fock)
                .map(|n| psi_t[2 * n + 1].norm_sqr())
                .sum();
            
            let p_analytical = self.analytical_excited_population(t, 0);
            let error = (p_excited - p_analytical).abs();
            errors.push(error);
        }
        
        let max_error = errors.iter().cloned().fold(0.0_f64, f64::max);
        let mean_error = errors.iter().sum::<f64>() / errors.len() as f64;
        let passed = max_error < self.tolerance;
        
        details = format!(
            "Jaynes-Cummings: g={}, Δ={}, n_fock={}, {} time points",
            self.coupling, self.detuning, self.n_fock, self.times.len()
        );
        
        BenchmarkResult {
            name: "Jaynes-Cummings".to_string(),
            passed,
            max_error,
            mean_error,
            tolerance: self.tolerance,
            runtime_ms: start.elapsed().as_secs_f64() * 1000.0,
            details,
        }
    }
}

/// Transverse-field Ising model benchmark
/// 
/// H = -J Σ σᵢᶻσᵢ₊₁ᶻ - h Σ σᵢˣ
/// 
/// Tests ground state energy and magnetization against exact solutions.
pub struct IsingChainBenchmark {
    /// Number of spins
    pub n_spins: usize,
    /// Coupling strength J
    pub coupling_j: f64,
    /// Transverse field h
    pub field_h: f64,
    /// Periodic boundary conditions
    pub periodic: bool,
    /// Tolerance
    pub tolerance: f64,
}

impl Default for IsingChainBenchmark {
    fn default() -> Self {
        Self {
            n_spins: 6,
            coupling_j: 1.0,
            field_h: 0.5,
            periodic: true,
            tolerance: 1e-6,
        }
    }
}

impl IsingChainBenchmark {
    /// Build the Ising Hamiltonian
    pub fn build_hamiltonian(&self) -> Array2<Complex64> {
        let dim = 1 << self.n_spins; // 2^n
        let mut h = Array2::zeros((dim, dim));
        
        // Pauli matrices
        let sigma_z = |i: usize, state: usize| -> f64 {
            if (state >> i) & 1 == 0 { 1.0 } else { -1.0 }
        };
        
        let sigma_x_flip = |i: usize, state: usize| -> usize {
            state ^ (1 << i)
        };
        
        for state in 0..dim {
            // ZZ interaction: -J Σ σᵢᶻσᵢ₊₁ᶻ
            let mut zz_energy = 0.0;
            let n_bonds = if self.periodic { self.n_spins } else { self.n_spins - 1 };
            
            for i in 0..n_bonds {
                let j = (i + 1) % self.n_spins;
                zz_energy += sigma_z(i, state) * sigma_z(j, state);
            }
            h[[state, state]] += Complex64::new(-self.coupling_j * zz_energy, 0.0);
            
            // Transverse field: -h Σ σᵢˣ
            for i in 0..self.n_spins {
                let flipped = sigma_x_flip(i, state);
                h[[state, flipped]] += Complex64::new(-self.field_h, 0.0);
            }
        }
        
        h
    }

    /// Analytical ground state energy for infinite chain (thermodynamic limit)
    /// E₀/N = -(1/π) ∫₀^π √(J² + h² - 2Jh cos(k)) dk
    pub fn analytical_ground_state_energy_density(&self) -> f64 {
        let j = self.coupling_j;
        let h = self.field_h;
        
        // Numerical integration
        let n_points = 1000;
        let mut integral = 0.0;
        
        for i in 0..n_points {
            let k = PI * (i as f64 + 0.5) / n_points as f64;
            let epsilon_k = (j * j + h * h - 2.0 * j * h * k.cos()).sqrt();
            integral += epsilon_k;
        }
        
        -integral / n_points as f64
    }

    /// Run the benchmark
    pub fn run<F>(&self, ground_state_fn: F) -> BenchmarkResult
    where
        F: Fn(&Array2<Complex64>) -> (f64, Array1<Complex64>),
    {
        let start = Instant::now();
        
        let h = self.build_hamiltonian();
        let (energy, _ground_state) = ground_state_fn(&h);
        
        let energy_density = energy / self.n_spins as f64;
        let analytical_density = self.analytical_ground_state_energy_density();
        
        // For finite systems, there's a finite-size correction
        // We use a looser tolerance for small systems
        let finite_size_tolerance = self.tolerance + 0.1 / self.n_spins as f64;
        
        let error = (energy_density - analytical_density).abs();
        let passed = error < finite_size_tolerance;
        
        let details = format!(
            "Ising chain: N={}, J={}, h={}, E/N={:.6} (analytical: {:.6})",
            self.n_spins, self.coupling_j, self.field_h, energy_density, analytical_density
        );
        
        BenchmarkResult {
            name: "Ising Chain".to_string(),
            passed,
            max_error: error,
            mean_error: error,
            tolerance: finite_size_tolerance,
            runtime_ms: start.elapsed().as_secs_f64() * 1000.0,
            details,
        }
    }
}

/// Harmonic oscillator benchmark
/// 
/// Tests coherent state evolution and energy eigenvalues.
pub struct HarmonicOscillatorBenchmark {
    /// Frequency ω
    pub omega: f64,
    /// Number of Fock states
    pub n_fock: usize,
    /// Coherent state amplitude α
    pub alpha: Complex64,
    /// Time points
    pub times: Vec<f64>,
    /// Tolerance
    pub tolerance: f64,
}

impl Default for HarmonicOscillatorBenchmark {
    fn default() -> Self {
        Self {
            omega: 1.0,
            n_fock: 20,
            alpha: Complex64::new(2.0, 0.0),
            times: (0..100).map(|i| i as f64 * 0.1).collect(),
            tolerance: 1e-8,
        }
    }
}

impl HarmonicOscillatorBenchmark {
    /// Build harmonic oscillator Hamiltonian H = ω(a†a + 1/2)
    pub fn build_hamiltonian(&self) -> Array2<Complex64> {
        let mut h = Array2::zeros((self.n_fock, self.n_fock));
        
        for n in 0..self.n_fock {
            h[[n, n]] = Complex64::new(self.omega * (n as f64 + 0.5), 0.0);
        }
        
        h
    }

    /// Create coherent state |α⟩ = e^(-|α|²/2) Σ (α^n/√n!) |n⟩
    pub fn coherent_state(&self) -> Array1<Complex64> {
        let mut psi = Array1::zeros(self.n_fock);
        let norm_factor = (-self.alpha.norm_sqr() / 2.0).exp();
        
        let mut alpha_n = Complex64::new(1.0, 0.0);
        let mut factorial_sqrt = 1.0;
        
        for n in 0..self.n_fock {
            if n > 0 {
                alpha_n *= self.alpha;
                factorial_sqrt *= (n as f64).sqrt();
            }
            psi[n] = norm_factor * alpha_n / factorial_sqrt;
        }
        
        psi
    }

    /// Analytical coherent state at time t: |α(t)⟩ = |α e^(-iωt)⟩
    /// Note: The coherent state evolves as |α e^(-iωt)⟩ with a global phase
    pub fn analytical_coherent_state(&self, t: f64) -> Array1<Complex64> {
        let alpha_t = self.alpha * Complex64::new(0.0, -self.omega * t).exp();
        
        let mut psi = Array1::zeros(self.n_fock);
        let norm_factor = (-alpha_t.norm_sqr() / 2.0).exp();
        
        let mut alpha_n = Complex64::new(1.0, 0.0);
        let mut factorial_sqrt = 1.0;
        
        // Global phase from zero-point energy
        let global_phase = Complex64::new(0.0, -self.omega * t / 2.0).exp();
        
        for n in 0..self.n_fock {
            if n > 0 {
                alpha_n *= alpha_t;
                factorial_sqrt *= (n as f64).sqrt();
            }
            psi[n] = global_phase * norm_factor * alpha_n / factorial_sqrt;
        }
        
        psi
    }

    /// Run the benchmark
    pub fn run<F>(&self, evolve_fn: F) -> BenchmarkResult
    where
        F: Fn(&Array2<Complex64>, &Array1<Complex64>, f64) -> Array1<Complex64>,
    {
        let start = Instant::now();
        
        let h = self.build_hamiltonian();
        let psi0 = self.coherent_state();
        
        let mut errors = Vec::new();
        
        for &t in &self.times {
            let psi_numerical = evolve_fn(&h, &psi0, t);
            let psi_analytical = self.analytical_coherent_state(t);
            
            // Compute fidelity |⟨ψ_num|ψ_ana⟩|²
            let overlap: Complex64 = psi_numerical.iter()
                .zip(psi_analytical.iter())
                .map(|(a, b)| a.conj() * b)
                .sum();
            
            let fidelity = overlap.norm_sqr();
            let error = 1.0 - fidelity;
            errors.push(error);
        }
        
        let max_error = errors.iter().cloned().fold(0.0_f64, f64::max);
        let mean_error = errors.iter().sum::<f64>() / errors.len() as f64;
        let passed = max_error < self.tolerance;
        
        let details = format!(
            "Harmonic oscillator: ω={}, n_fock={}, α={:.2}, {} time points",
            self.omega, self.n_fock, self.alpha.re, self.times.len()
        );
        
        BenchmarkResult {
            name: "Harmonic Oscillator".to_string(),
            passed,
            max_error,
            mean_error,
            tolerance: self.tolerance,
            runtime_ms: start.elapsed().as_secs_f64() * 1000.0,
            details,
        }
    }
}

/// Run all benchmarks and return results
pub fn run_all_benchmarks<F, G>(
    evolve_fn: F,
    ground_state_fn: G,
) -> Vec<BenchmarkResult>
where
    F: Fn(&Array2<Complex64>, &Array1<Complex64>, f64) -> Array1<Complex64> + Clone,
    G: Fn(&Array2<Complex64>) -> (f64, Array1<Complex64>),
{
    let mut results = Vec::new();
    
    // Jaynes-Cummings
    let jc = JaynesCummingsBenchmark::default();
    results.push(jc.run(evolve_fn.clone()));
    
    // Ising chain
    let ising = IsingChainBenchmark::default();
    results.push(ising.run(ground_state_fn));
    
    // Harmonic oscillator
    let ho = HarmonicOscillatorBenchmark::default();
    results.push(ho.run(evolve_fn));
    
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Simple matrix exponential for testing (Taylor series)
    fn matrix_exp(h: &Array2<Complex64>, t: f64) -> Array2<Complex64> {
        let n = h.nrows();
        let mut result = Array2::eye(n).mapv(|x| Complex64::new(x, 0.0));
        let mut term = result.clone();
        let ht = h.mapv(|x| x * Complex64::new(0.0, -t));
        
        for k in 1..50 {
            term = term.dot(&ht) / Complex64::new(k as f64, 0.0);
            result = &result + &term;
            
            let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            if norm < 1e-15 {
                break;
            }
        }
        
        result
    }

    fn evolve(h: &Array2<Complex64>, psi: &Array1<Complex64>, t: f64) -> Array1<Complex64> {
        let u = matrix_exp(h, t);
        u.dot(psi)
    }

    fn ground_state(h: &Array2<Complex64>) -> (f64, Array1<Complex64>) {
        // Power iteration for smallest eigenvalue
        let n = h.nrows();
        let mut v = Array1::from_elem(n, Complex64::new(1.0 / (n as f64).sqrt(), 0.0));
        
        // Shift to make smallest eigenvalue largest in magnitude
        let shift = 100.0;
        let h_shifted = h.mapv(|x| x + Complex64::new(shift, 0.0) * Complex64::new(1.0, 0.0));
        let h_inv_approx = {
            // Use (shift*I - H)^(-1) approximation via Neumann series
            let mut result = Array2::eye(n).mapv(|x: f64| Complex64::new(x / shift, 0.0));
            let h_norm = h.mapv(|x| x / Complex64::new(shift, 0.0));
            let mut term = result.clone();
            
            for _ in 0..20 {
                term = term.dot(&h_norm);
                result = &result + &term;
            }
            result
        };
        
        // Power iteration
        for _ in 0..100 {
            v = h_inv_approx.dot(&v);
            let norm: f64 = v.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            v.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        }
        
        // Compute energy
        let hv = h.dot(&v);
        let energy: f64 = v.iter().zip(hv.iter()).map(|(a, b)| (a.conj() * b).re).sum();
        
        (energy, v)
    }

    #[test]
    fn test_jaynes_cummings_hamiltonian() {
        let jc = JaynesCummingsBenchmark {
            coupling: 1.0,
            detuning: 0.0,
            n_fock: 5,
            ..Default::default()
        };
        
        let h = jc.build_hamiltonian();
        
        // Check Hermiticity
        for i in 0..h.nrows() {
            for j in 0..h.ncols() {
                let diff = (h[[i, j]] - h[[j, i]].conj()).norm();
                assert!(diff < 1e-10, "Hamiltonian not Hermitian at ({}, {})", i, j);
            }
        }
    }

    #[test]
    fn test_ising_hamiltonian() {
        let ising = IsingChainBenchmark {
            n_spins: 4,
            coupling_j: 1.0,
            field_h: 0.5,
            periodic: true,
            tolerance: 1e-6,
        };
        
        let h = ising.build_hamiltonian();
        
        // Check Hermiticity
        for i in 0..h.nrows() {
            for j in 0..h.ncols() {
                let diff = (h[[i, j]] - h[[j, i]].conj()).norm();
                assert!(diff < 1e-10, "Hamiltonian not Hermitian");
            }
        }
    }

    #[test]
    fn test_harmonic_oscillator_coherent_state() {
        let ho = HarmonicOscillatorBenchmark::default();
        let psi = ho.coherent_state();
        
        // Check normalization (with reasonable tolerance for truncated Fock space)
        let norm: f64 = psi.iter().map(|x| x.norm_sqr()).sum();
        assert!((norm - 1.0).abs() < 1e-6, "Coherent state not normalized: {}", norm);
    }

    #[test]
    fn test_harmonic_oscillator_benchmark() {
        let ho = HarmonicOscillatorBenchmark {
            omega: 1.0,
            n_fock: 15,
            alpha: Complex64::new(1.0, 0.0),
            times: (0..20).map(|i| i as f64 * 0.1).collect(),
            tolerance: 1e-6,
        };
        
        let result = ho.run(evolve);
        assert!(result.passed, "Harmonic oscillator benchmark failed: {}", result.summary());
    }

    #[test]
    fn test_analytical_rabi_oscillation() {
        let jc = JaynesCummingsBenchmark {
            coupling: 1.0,
            detuning: 0.0,
            ..Default::default()
        };
        
        // At t=0, P_e should be 1
        let p0 = jc.analytical_excited_population(0.0, 0);
        assert!((p0 - 1.0).abs() < 1e-10);
        
        // At t=π/(2g), P_e should be 0 (for resonance)
        let t_half = PI / (2.0 * jc.coupling);
        let p_half = jc.analytical_excited_population(t_half, 0);
        assert!(p_half < 0.01, "P_e at half period = {}", p_half);
    }
}
