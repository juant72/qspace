//! Hierarchical Equations of Motion (HEOM)
//!
//! Non-perturbative method for open quantum systems with structured environments.
//! Exact treatment of non-Markovian dynamics and strong system-bath coupling.

use ndarray::{Array1, Array2, Array3};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Drude-Lorentz spectral density: J(ω) = 2λγω / (ω² + γ²)
#[derive(Clone, Debug)]
pub struct DrudeLorentzBath {
    /// Reorganization energy λ
    pub lambda: f64,
    /// Cutoff frequency γ
    pub gamma: f64,
    /// Temperature (in units where kB = 1)
    pub temperature: f64,
}

impl DrudeLorentzBath {
    pub fn new(lambda: f64, gamma: f64, temperature: f64) -> Self {
        Self { lambda, gamma, temperature }
    }

    /// Spectral density J(ω)
    pub fn spectral_density(&self, omega: f64) -> f64 {
        2.0 * self.lambda * self.gamma * omega / (omega * omega + self.gamma * self.gamma)
    }

    /// Matsubara frequencies: ν_k = 2πkT
    pub fn matsubara_frequency(&self, k: usize) -> f64 {
        2.0 * PI * (k as f64) * self.temperature
    }

    /// Correlation function coefficients for HEOM
    /// C(t) = Σ_k c_k exp(-ν_k t)
    pub fn correlation_coefficients(&self, n_matsubara: usize) -> Vec<(Complex64, Complex64)> {
        let mut coeffs = Vec::new();
        let beta = 1.0 / self.temperature;

        // Drude pole contribution
        let c0 = Complex64::new(
            self.lambda * self.gamma * (1.0 / (beta * self.gamma).tanh() - 1.0),
            -self.lambda * self.gamma,
        );
        let nu0 = Complex64::new(self.gamma, 0.0);
        coeffs.push((c0, nu0));

        // Matsubara terms
        for k in 1..=n_matsubara {
            let nu_k = self.matsubara_frequency(k);
            let c_k = Complex64::new(
                4.0 * self.lambda * self.gamma * self.temperature * nu_k
                    / ((nu_k * nu_k - self.gamma * self.gamma)),
                0.0,
            );
            coeffs.push((c_k, Complex64::new(nu_k, 0.0)));
        }

        coeffs
    }
}

/// Configuration for HEOM solver
#[derive(Clone, Debug)]
pub struct HEOMConfig {
    /// Maximum hierarchy depth
    pub max_depth: usize,
    /// Number of Matsubara terms
    pub n_matsubara: usize,
    /// Time step
    pub dt: f64,
    /// Convergence tolerance
    pub tolerance: f64,
}

impl Default for HEOMConfig {
    fn default() -> Self {
        Self {
            max_depth: 5,
            n_matsubara: 2,
            dt: 0.01,
            tolerance: 1e-8,
        }
    }
}

/// Multi-index for hierarchy levels
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HierarchyIndex {
    /// Indices for each bath mode
    pub indices: Vec<usize>,
}

impl HierarchyIndex {
    pub fn new(n_modes: usize) -> Self {
        Self {
            indices: vec![0; n_modes],
        }
    }

    pub fn depth(&self) -> usize {
        self.indices.iter().sum()
    }

    /// Generate index with one mode incremented
    pub fn increment(&self, mode: usize) -> Self {
        let mut new_indices = self.indices.clone();
        new_indices[mode] += 1;
        Self { indices: new_indices }
    }

    /// Generate index with one mode decremented (if possible)
    pub fn decrement(&self, mode: usize) -> Option<Self> {
        if self.indices[mode] > 0 {
            let mut new_indices = self.indices.clone();
            new_indices[mode] -= 1;
            Some(Self { indices: new_indices })
        } else {
            None
        }
    }
}

/// Auxiliary density operator in the hierarchy
#[derive(Clone)]
pub struct AuxiliaryDensityOperator {
    /// The density matrix
    pub rho: Array2<Complex64>,
    /// Hierarchy index
    pub index: HierarchyIndex,
}

/// HEOM Solver for non-Markovian open quantum systems
pub struct HEOMSolver {
    config: HEOMConfig,
    /// System Hamiltonian
    system_hamiltonian: Array2<Complex64>,
    /// System-bath coupling operator
    coupling_operator: Array2<Complex64>,
    /// Bath parameters
    bath: DrudeLorentzBath,
    /// Correlation coefficients (c_k, ν_k)
    correlation_coeffs: Vec<(Complex64, Complex64)>,
    /// System dimension
    dim: usize,
}

impl HEOMSolver {
    pub fn new(
        config: HEOMConfig,
        system_hamiltonian: Array2<Complex64>,
        coupling_operator: Array2<Complex64>,
        bath: DrudeLorentzBath,
    ) -> Self {
        let dim = system_hamiltonian.nrows();
        let correlation_coeffs = bath.correlation_coefficients(config.n_matsubara);

        Self {
            config,
            system_hamiltonian,
            coupling_operator,
            bath,
            correlation_coeffs,
            dim,
        }
    }

    /// Number of bath modes (Drude + Matsubara)
    fn n_modes(&self) -> usize {
        self.correlation_coeffs.len()
    }

    /// Generate all hierarchy indices up to max_depth
    fn generate_hierarchy_indices(&self) -> Vec<HierarchyIndex> {
        let n_modes = self.n_modes();
        let mut indices = vec![HierarchyIndex::new(n_modes)];
        
        // Generate indices level by level
        for _depth in 1..=self.config.max_depth {
            let current_len = indices.len();
            for i in 0..current_len {
                if indices[i].depth() < self.config.max_depth {
                    for mode in 0..n_modes {
                        let new_idx = indices[i].increment(mode);
                        if new_idx.depth() <= self.config.max_depth 
                            && !indices.contains(&new_idx) {
                            indices.push(new_idx);
                        }
                    }
                }
            }
        }

        indices
    }

    /// Commutator [A, B]
    fn commutator(&self, a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
        a.dot(b) - b.dot(a)
    }

    /// Anti-commutator {A, B}
    fn anticommutator(&self, a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
        a.dot(b) + b.dot(a)
    }

    /// Compute derivative of auxiliary density operator
    fn compute_derivative(
        &self,
        ados: &[AuxiliaryDensityOperator],
        idx_map: &std::collections::HashMap<Vec<usize>, usize>,
    ) -> Vec<Array2<Complex64>> {
        let n_ados = ados.len();
        let mut derivatives = vec![Array2::zeros((self.dim, self.dim)); n_ados];
        let i_unit = Complex64::new(0.0, 1.0);

        for (ado_idx, ado) in ados.iter().enumerate() {
            let mut drho = Array2::zeros((self.dim, self.dim));

            // System Liouvillian: -i[H_S, ρ]
            drho = &drho - &(i_unit * self.commutator(&self.system_hamiltonian, &ado.rho));

            // Damping term: -Σ_k n_k ν_k ρ
            let damping: Complex64 = ado.index.indices.iter()
                .zip(self.correlation_coeffs.iter())
                .map(|(&n, (_, nu))| Complex64::new(n as f64, 0.0) * nu)
                .sum();
            drho = &drho - &(damping * &ado.rho);

            // Coupling to lower tier: -i Σ_k n_k [Q, ρ_{n-e_k}]
            for (mode, &n_k) in ado.index.indices.iter().enumerate() {
                if n_k > 0 {
                    if let Some(lower_idx) = ado.index.decrement(mode) {
                        if let Some(&lower_ado_idx) = idx_map.get(&lower_idx.indices) {
                            let (c_k, _) = self.correlation_coeffs[mode];
                            let factor = Complex64::new(n_k as f64, 0.0) * c_k;
                            let term = self.commutator(&self.coupling_operator, &ados[lower_ado_idx].rho);
                            drho = &drho - &(i_unit * factor * term);
                        }
                    }
                }
            }

            // Coupling to higher tier: -i Σ_k [Q, ρ_{n+e_k}]
            for mode in 0..self.n_modes() {
                let higher_idx = ado.index.increment(mode);
                if higher_idx.depth() <= self.config.max_depth {
                    if let Some(&higher_ado_idx) = idx_map.get(&higher_idx.indices) {
                        let term = self.commutator(&self.coupling_operator, &ados[higher_ado_idx].rho);
                        drho = &drho - &(i_unit * term);
                    }
                }
            }

            derivatives[ado_idx] = drho;
        }

        derivatives
    }

    /// Initialize hierarchy with system density matrix
    pub fn initialize(&self, rho0: Array2<Complex64>) -> Vec<AuxiliaryDensityOperator> {
        let indices = self.generate_hierarchy_indices();
        let mut ados = Vec::new();

        for idx in indices {
            let rho = if idx.depth() == 0 {
                rho0.clone()
            } else {
                Array2::zeros((self.dim, self.dim))
            };
            ados.push(AuxiliaryDensityOperator { rho, index: idx });
        }

        ados
    }

    /// Evolve the hierarchy for one time step using RK4
    pub fn step(&self, ados: &mut Vec<AuxiliaryDensityOperator>) {
        let dt = self.config.dt;
        let n_ados = ados.len();

        // Build index map for fast lookup
        let idx_map: std::collections::HashMap<Vec<usize>, usize> = ados.iter()
            .enumerate()
            .map(|(i, ado)| (ado.index.indices.clone(), i))
            .collect();

        // RK4 integration
        let k1 = self.compute_derivative(ados, &idx_map);

        // k2
        let mut ados_temp: Vec<AuxiliaryDensityOperator> = ados.iter()
            .zip(k1.iter())
            .map(|(ado, dk)| AuxiliaryDensityOperator {
                rho: &ado.rho + &(dk * Complex64::new(dt / 2.0, 0.0)),
                index: ado.index.clone(),
            })
            .collect();
        let k2 = self.compute_derivative(&ados_temp, &idx_map);

        // k3
        for i in 0..n_ados {
            ados_temp[i].rho = &ados[i].rho + &(&k2[i] * Complex64::new(dt / 2.0, 0.0));
        }
        let k3 = self.compute_derivative(&ados_temp, &idx_map);

        // k4
        for i in 0..n_ados {
            ados_temp[i].rho = &ados[i].rho + &(&k3[i] * Complex64::new(dt, 0.0));
        }
        let k4 = self.compute_derivative(&ados_temp, &idx_map);

        // Update
        for i in 0..n_ados {
            let update = (&k1[i] + &(&k2[i] * Complex64::new(2.0, 0.0)) 
                + &(&k3[i] * Complex64::new(2.0, 0.0)) + &k4[i]) 
                * Complex64::new(dt / 6.0, 0.0);
            ados[i].rho = &ados[i].rho + &update;
        }
    }

    /// Get the physical density matrix (top of hierarchy)
    pub fn get_density_matrix(&self, ados: &[AuxiliaryDensityOperator]) -> Array2<Complex64> {
        ados.iter()
            .find(|ado| ado.index.depth() == 0)
            .map(|ado| ado.rho.clone())
            .unwrap_or_else(|| Array2::zeros((self.dim, self.dim)))
    }

    /// Evolve for a given time and return trajectory
    pub fn evolve(
        &self,
        rho0: Array2<Complex64>,
        total_time: f64,
    ) -> Vec<(f64, Array2<Complex64>)> {
        let n_steps = (total_time / self.config.dt) as usize;
        let mut ados = self.initialize(rho0);
        let mut trajectory = Vec::new();

        trajectory.push((0.0, self.get_density_matrix(&ados)));

        for step in 1..=n_steps {
            self.step(&mut ados);
            let t = step as f64 * self.config.dt;
            trajectory.push((t, self.get_density_matrix(&ados)));
        }

        trajectory
    }

    /// Compute expectation value of an observable
    pub fn expectation_value(
        &self,
        rho: &Array2<Complex64>,
        observable: &Array2<Complex64>,
    ) -> Complex64 {
        let mut trace = Complex64::new(0.0, 0.0);
        let product = observable.dot(rho);
        for i in 0..self.dim {
            trace += product[[i, i]];
        }
        trace
    }
}

/// Simplified HEOM for two-level system (spin-boson model)
pub struct SpinBosonHEOM {
    /// Energy splitting ε
    pub epsilon: f64,
    /// Tunneling Δ
    pub delta: f64,
    /// Bath parameters
    pub bath: DrudeLorentzBath,
    /// HEOM configuration
    pub config: HEOMConfig,
}

impl SpinBosonHEOM {
    pub fn new(epsilon: f64, delta: f64, bath: DrudeLorentzBath, config: HEOMConfig) -> Self {
        Self { epsilon, delta, bath, config }
    }

    /// Build system Hamiltonian: H_S = ε/2 σ_z + Δ/2 σ_x
    pub fn system_hamiltonian(&self) -> Array2<Complex64> {
        let mut h = Array2::zeros((2, 2));
        h[[0, 0]] = Complex64::new(self.epsilon / 2.0, 0.0);
        h[[1, 1]] = Complex64::new(-self.epsilon / 2.0, 0.0);
        h[[0, 1]] = Complex64::new(self.delta / 2.0, 0.0);
        h[[1, 0]] = Complex64::new(self.delta / 2.0, 0.0);
        h
    }

    /// Coupling operator: Q = σ_z
    pub fn coupling_operator(&self) -> Array2<Complex64> {
        let mut q = Array2::zeros((2, 2));
        q[[0, 0]] = Complex64::new(1.0, 0.0);
        q[[1, 1]] = Complex64::new(-1.0, 0.0);
        q
    }

    /// Create HEOM solver
    pub fn solver(&self) -> HEOMSolver {
        HEOMSolver::new(
            self.config.clone(),
            self.system_hamiltonian(),
            self.coupling_operator(),
            self.bath.clone(),
        )
    }

    /// Compute population dynamics P(t) = ⟨σ_z⟩
    pub fn population_dynamics(&self, rho0: Array2<Complex64>, total_time: f64) -> Vec<(f64, f64)> {
        let solver = self.solver();
        let trajectory = solver.evolve(rho0, total_time);
        let sigma_z = self.coupling_operator();

        trajectory.iter()
            .map(|(t, rho)| {
                let pop = solver.expectation_value(rho, &sigma_z).re;
                (*t, pop)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drude_lorentz_spectral_density() {
        let bath = DrudeLorentzBath::new(0.1, 1.0, 1.0);
        
        // At ω = γ, J(γ) = λγ
        let j_gamma = bath.spectral_density(1.0);
        assert!((j_gamma - 0.1).abs() < 1e-10);
        
        // J(0) = 0
        let j_zero = bath.spectral_density(0.0);
        assert!(j_zero.abs() < 1e-10);
    }

    #[test]
    fn test_hierarchy_index() {
        let idx = HierarchyIndex::new(3);
        assert_eq!(idx.depth(), 0);
        
        let idx1 = idx.increment(0);
        assert_eq!(idx1.depth(), 1);
        assert_eq!(idx1.indices, vec![1, 0, 0]);
        
        let idx2 = idx1.increment(1);
        assert_eq!(idx2.depth(), 2);
        assert_eq!(idx2.indices, vec![1, 1, 0]);
        
        let idx_dec = idx2.decrement(0).unwrap();
        assert_eq!(idx_dec.indices, vec![0, 1, 0]);
    }

    #[test]
    fn test_heom_initialization() {
        let bath = DrudeLorentzBath::new(0.1, 1.0, 1.0);
        let config = HEOMConfig {
            max_depth: 2,
            n_matsubara: 1,
            dt: 0.01,
            tolerance: 1e-8,
        };
        
        let h_s = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        let q = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        
        let solver = HEOMSolver::new(config, h_s, q, bath);
        
        let rho0 = Array2::eye(2).mapv(|x: f64| Complex64::new(x / 2.0, 0.0));
        let ados = solver.initialize(rho0.clone());
        
        // Check that we have multiple ADOs
        assert!(ados.len() > 1);
        
        // Check that top level is initialized
        let top = solver.get_density_matrix(&ados);
        assert!((top[[0, 0]].re - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_spin_boson_creation() {
        let bath = DrudeLorentzBath::new(0.1, 1.0, 1.0);
        let config = HEOMConfig::default();
        
        let sb = SpinBosonHEOM::new(0.0, 1.0, bath, config);
        
        let h = sb.system_hamiltonian();
        
        // Check Hamiltonian structure
        assert!((h[[0, 1]].re - 0.5).abs() < 1e-10);
        assert!((h[[1, 0]].re - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_correlation_coefficients() {
        let bath = DrudeLorentzBath::new(0.1, 1.0, 1.0);
        let coeffs = bath.correlation_coefficients(2);
        
        // Should have 3 terms: 1 Drude + 2 Matsubara
        assert_eq!(coeffs.len(), 3);
        
        // First term is Drude pole
        let (_, nu0) = coeffs[0];
        assert!((nu0.re - 1.0).abs() < 1e-10);  // γ = 1.0
    }

    #[test]
    fn test_heom_trace_preservation() {
        let bath = DrudeLorentzBath::new(0.01, 1.0, 1.0);
        let config = HEOMConfig {
            max_depth: 2,
            n_matsubara: 1,
            dt: 0.01,
            tolerance: 1e-8,
        };
        
        let sb = SpinBosonHEOM::new(0.0, 1.0, bath, config);
        let solver = sb.solver();
        
        // Start in |0⟩⟨0|
        let mut rho0 = Array2::zeros((2, 2));
        rho0[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let mut ados = solver.initialize(rho0);
        
        // Evolve a few steps
        for _ in 0..10 {
            solver.step(&mut ados);
        }
        
        let rho = solver.get_density_matrix(&ados);
        let trace = rho[[0, 0]] + rho[[1, 1]];
        
        // Trace should be preserved (approximately)
        assert!((trace.re - 1.0).abs() < 0.1, "Trace = {}", trace.re);
    }
}
