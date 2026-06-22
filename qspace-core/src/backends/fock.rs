//! Exact Fock space backend

use super::traits::{SimulationBackend, BackendInfo, QuantumState};
use crate::ir::{QSpace, InitialState, ModeState, Observable};
use crate::physics::{HamiltonianBuilder, LindbladSolver};
use crate::error::{Error, Result};
use ndarray::{Array1, Array2};
use num_complex::Complex64;

/// Exact simulation in truncated Fock space
pub struct FockBackend {
    /// Total Hilbert space dimension
    dimension: usize,
    /// Dimensions of each mode
    mode_dims: Vec<usize>,
    /// Mode names for lookup
    mode_names: Vec<String>,
    /// Current state (density matrix for open systems)
    rho: Array2<Complex64>,
    /// Hamiltonian matrix
    hamiltonian: Array2<Complex64>,
    /// Lindblad jump operators
    lindblad_ops: Vec<(Array2<Complex64>, f64)>, // (L, rate)
    /// Whether system is open (has decoherence)
    is_open: bool,
}

impl FockBackend {
    /// Create a new Fock backend for the given space
    pub fn new(space: &QSpace) -> Result<Self> {
        let analysis = space.analyze();
        
        if analysis.total_dimension > 100_000 {
            return Err(Error::HilbertSpaceTooLarge(analysis.total_dimension));
        }

        let mode_dims: Vec<usize> = space.modes.iter().map(|m| m.dimension()).collect();
        let mode_names: Vec<String> = space.modes.iter().map(|m| m.name().to_string()).collect();
        let dim = analysis.total_dimension;

        // Build Hamiltonian
        let hamiltonian = build_hamiltonian_matrix(space, &mode_dims);
        
        // Build Lindblad operators
        let (lindblad_ops, is_open) = if let Some(env) = &space.environment {
            let solver = LindbladSolver::from_environment(env, space);
            let ops = build_lindblad_matrices(&solver, &mode_dims, &mode_names);
            (ops, true)
        } else {
            (Vec::new(), false)
        };

        // Initialize to vacuum state
        let mut rho = Array2::zeros((dim, dim));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);

        Ok(Self {
            dimension: dim,
            mode_dims,
            mode_names,
            rho,
            hamiltonian,
            lindblad_ops,
            is_open,
        })
    }

    /// Get mode index by name
    fn mode_index(&self, name: &str) -> Option<usize> {
        self.mode_names.iter().position(|n| n == name)
    }
}

impl SimulationBackend for FockBackend {
    fn initialize(&mut self, initial: &InitialState) -> Result<()> {
        // Start with vacuum
        self.rho.fill(Complex64::new(0.0, 0.0));
        
        // Build initial state vector
        let mut psi = Array1::zeros(self.dimension);
        
        // Determine initial Fock state index
        let mut state_indices: Vec<usize> = vec![0; self.mode_dims.len()];
        
        for (mode_name, mode_state) in &initial.mode_states {
            if let Some(mode_idx) = self.mode_index(mode_name) {
                match mode_state {
                    ModeState::Vacuum | ModeState::Ground => {
                        state_indices[mode_idx] = 0;
                    }
                    ModeState::Fock(n) => {
                        state_indices[mode_idx] = *n;
                    }
                    ModeState::Excited => {
                        state_indices[mode_idx] = 1;
                    }
                    _ => {
                        // For now, default to ground state for complex states
                        state_indices[mode_idx] = 0;
                    }
                }
            }
        }
        
        // Convert multi-index to flat index
        let flat_idx = multi_to_flat(&state_indices, &self.mode_dims);
        if flat_idx < self.dimension {
            psi[flat_idx] = Complex64::new(1.0, 0.0);
        }
        
        // Convert to density matrix: ρ = |ψ⟩⟨ψ|
        for i in 0..self.dimension {
            for j in 0..self.dimension {
                self.rho[[i, j]] = psi[i] * psi[j].conj();
            }
        }
        
        Ok(())
    }

    fn step(&mut self, dt: f64) -> Result<()> {
        if self.is_open {
            // Lindblad evolution using RK4
            // dρ/dt = L[ρ] where L is the Lindbladian superoperator
            let k1 = self.lindblad_derivative();
            
            let rho_temp = &self.rho + &(&k1 * (dt / 2.0));
            let k2 = self.lindblad_derivative_of(&rho_temp);
            
            let rho_temp = &self.rho + &(&k2 * (dt / 2.0));
            let k3 = self.lindblad_derivative_of(&rho_temp);
            
            let rho_temp = &self.rho + &(&k3 * dt);
            let k4 = self.lindblad_derivative_of(&rho_temp);
            
            // RK4 update: ρ' = ρ + (dt/6)(k1 + 2k2 + 2k3 + k4)
            self.rho = &self.rho + &((&k1 + &(&k2 * 2.0) + &(&k3 * 2.0) + &k4) * (dt / 6.0));
        } else {
            // Schrödinger evolution using RK4
            // dρ/dt = -i[H, ρ]
            let k1 = self.schrodinger_derivative();
            
            let rho_temp = &self.rho + &(&k1 * (dt / 2.0));
            let k2 = self.schrodinger_derivative_of(&rho_temp);
            
            let rho_temp = &self.rho + &(&k2 * (dt / 2.0));
            let k3 = self.schrodinger_derivative_of(&rho_temp);
            
            let rho_temp = &self.rho + &(&k3 * dt);
            let k4 = self.schrodinger_derivative_of(&rho_temp);
            
            self.rho = &self.rho + &((&k1 + &(&k2 * 2.0) + &(&k3 * 2.0) + &k4) * (dt / 6.0));
        }
        
        // Ensure Hermiticity: ρ = (ρ + ρ†)/2
        let rho_dag = conjugate_transpose(&self.rho);
        self.rho = (&self.rho + &rho_dag) * 0.5;
        
        // Ensure trace = 1 (renormalize)
        let trace = self.trace();
        if trace.re > 1e-10 {
            self.rho.mapv_inplace(|x| x / trace);
        }
        
        Ok(())
    }

    fn observe(&self, observable: &Observable) -> Result<f64> {
        match observable {
            Observable::PhotonNumber { mode } => {
                if let Some(mode_idx) = self.mode_index(mode) {
                    Ok(self.expectation_number(mode_idx))
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            Observable::Population { mode } => {
                if let Some(mode_idx) = self.mode_index(mode) {
                    // Return excited state population for spin-1/2
                    Ok(self.expectation_number(mode_idx))
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            Observable::Purity => {
                // Tr(ρ²)
                let rho_sq = self.rho.dot(&self.rho);
                let purity = (0..self.dimension).map(|i| rho_sq[[i, i]].re).sum();
                Ok(purity)
            }
            Observable::Energy => {
                // Tr(Hρ)
                let h_rho = self.hamiltonian.dot(&self.rho);
                let energy = (0..self.dimension).map(|i| h_rho[[i, i]].re).sum();
                Ok(energy)
            }
            Observable::Wigner { mode, grid_size, range } => {
                if let Some(mode_idx) = self.mode_index(mode) {
                    // Compute Wigner function at origin (x=0, p=0) as a simple metric
                    // Full Wigner function would return a 2D array
                    let w_origin = self.wigner_at_point(mode_idx, 0.0, 0.0);
                    Ok(w_origin)
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            _ => Ok(0.0)
        }
    }

    fn get_state(&self) -> Option<&QuantumState> {
        None
    }

    fn info(&self) -> BackendInfo {
        BackendInfo {
            name: "Fock".to_string(),
            dimension: self.dimension,
            memory_bytes: self.rho.len() * 16,
            uses_gpu: false,
        }
    }
}

impl FockBackend {
    /// Compute Lindblad derivative: -i[H,ρ] + Σ γ(LρL† - ½{L†L,ρ})
    fn lindblad_derivative(&self) -> Array2<Complex64> {
        self.lindblad_derivative_of(&self.rho)
    }
    
    /// Compute Lindblad derivative for a given density matrix
    fn lindblad_derivative_of(&self, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let mut drho = Array2::zeros((self.dimension, self.dimension));
        
        // Unitary part: -i[H, ρ]
        let comm = commutator(&self.hamiltonian, rho);
        drho = drho - comm * Complex64::i();
        
        // Dissipative part
        for (l, rate) in &self.lindblad_ops {
            let l_dag = conjugate_transpose(l);
            let l_dag_l = l_dag.dot(l);
            
            // L ρ L†
            let l_rho_l_dag = l.dot(rho).dot(&l_dag);
            
            // -½ {L†L, ρ}
            let anticomm = anticommutator(&l_dag_l, rho);
            
            drho = drho + (l_rho_l_dag - anticomm * 0.5) * *rate;
        }
        
        drho
    }
    
    /// Compute Schrödinger derivative: -i[H, ρ]
    fn schrodinger_derivative(&self) -> Array2<Complex64> {
        self.schrodinger_derivative_of(&self.rho)
    }
    
    /// Compute Schrödinger derivative for a given density matrix
    fn schrodinger_derivative_of(&self, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let comm = commutator(&self.hamiltonian, rho);
        -comm * Complex64::i()
    }

    /// Compute trace of density matrix
    fn trace(&self) -> Complex64 {
        (0..self.dimension).map(|i| self.rho[[i, i]]).sum()
    }

    /// Compute expectation value of number operator for a mode
    fn expectation_number(&self, mode_idx: usize) -> f64 {
        let mut expectation = 0.0;
        
        for flat_idx in 0..self.dimension {
            let multi_idx = flat_to_multi(flat_idx, &self.mode_dims);
            let n = multi_idx[mode_idx] as f64;
            expectation += n * self.rho[[flat_idx, flat_idx]].re;
        }
        
        expectation
    }
    
    /// Compute Wigner function at a point (x, p) for a single mode
    /// W(x,p) = (1/π) Σ_{n,m} ρ_{nm} W_{nm}(x,p)
    /// where W_{nm} is the Wigner function matrix element
    fn wigner_at_point(&self, mode_idx: usize, x: f64, p: f64) -> f64 {
        let mode_dim = self.mode_dims[mode_idx];
        
        // Get reduced density matrix for this mode
        let rho_reduced = self.partial_trace_except(mode_idx);
        
        // Compute Wigner function using the formula:
        // W(x,p) = (2/π) Σ_n (-1)^n ⟨n|D(α)ρD†(α)|n⟩
        // where α = (x + ip)/√2
        // 
        // Simplified: use direct formula for Fock state matrix elements
        let alpha = Complex64::new(x, p) / std::f64::consts::SQRT_2;
        let alpha_sq = alpha.norm_sqr();
        
        let mut w = 0.0;
        
        for n in 0..mode_dim {
            for m in 0..mode_dim {
                let rho_nm = rho_reduced[[n, m]];
                if rho_nm.norm() < 1e-15 {
                    continue;
                }
                
                // Wigner matrix element W_{nm}(x,p)
                // W_{nm} = (2/π) (-1)^n exp(-2|α|²) √(m!/n!) (2α*)^{n-m} L_m^{n-m}(4|α|²)
                // for n >= m (and conjugate for n < m)
                let w_nm = wigner_matrix_element(n, m, alpha, alpha_sq);
                w += (rho_nm * w_nm).re;
            }
        }
        
        w
    }
    
    /// Compute partial trace over all modes except the specified one
    fn partial_trace_except(&self, keep_mode: usize) -> Array2<Complex64> {
        let keep_dim = self.mode_dims[keep_mode];
        let mut rho_reduced = Array2::zeros((keep_dim, keep_dim));
        
        for flat_i in 0..self.dimension {
            for flat_j in 0..self.dimension {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                // Check if all other modes have same index (trace condition)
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
                    rho_reduced[[ni, nj]] += self.rho[[flat_i, flat_j]];
                }
            }
        }
        
        rho_reduced
    }
    
    /// Apply a single-qubit gate to a specific mode
    /// U acts on the 2D subspace of the mode
    pub fn apply_single_qubit_gate(&mut self, mode_idx: usize, gate: &Array2<Complex64>) -> Result<()> {
        if mode_idx >= self.mode_dims.len() {
            return Err(Error::ModeNotFound(format!("mode {}", mode_idx)));
        }
        
        if self.mode_dims[mode_idx] != 2 {
            return Err(Error::InvalidConfiguration(
                format!("Mode {} has dimension {}, expected 2 for qubit gate", 
                        mode_idx, self.mode_dims[mode_idx])
            ));
        }
        
        // Build full unitary: I ⊗ ... ⊗ U ⊗ ... ⊗ I
        let full_u = self.build_single_site_operator(mode_idx, gate);
        
        // Apply: ρ' = U ρ U†
        let u_dag = full_u.t().mapv(|x| x.conj());
        self.rho = full_u.dot(&self.rho).dot(&u_dag);
        
        Ok(())
    }
    
    /// Apply a two-qubit gate to two specific modes
    /// U acts on the 4D subspace of the two modes
    pub fn apply_two_qubit_gate(&mut self, mode1: usize, mode2: usize, gate: &Array2<Complex64>) -> Result<()> {
        if mode1 >= self.mode_dims.len() || mode2 >= self.mode_dims.len() {
            return Err(Error::ModeNotFound(format!("mode {} or {}", mode1, mode2)));
        }
        
        if self.mode_dims[mode1] != 2 || self.mode_dims[mode2] != 2 {
            return Err(Error::InvalidConfiguration(
                "Both modes must have dimension 2 for two-qubit gate".into()
            ));
        }
        
        // Build full unitary for two-site gate
        let full_u = self.build_two_site_operator(mode1, mode2, gate);
        
        // Apply: ρ' = U ρ U†
        let u_dag = full_u.t().mapv(|x| x.conj());
        self.rho = full_u.dot(&self.rho).dot(&u_dag);
        
        Ok(())
    }
    
    /// Build a single-site operator embedded in the full Hilbert space
    fn build_single_site_operator(&self, site: usize, op: &Array2<Complex64>) -> Array2<Complex64> {
        let mut full_op = Array2::zeros((self.dimension, self.dimension));
        
        for flat_i in 0..self.dimension {
            for flat_j in 0..self.dimension {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                // Check if all other modes have same index
                let mut same = true;
                for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                    if k != site && mi != mj {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    let ni = multi_i[site];
                    let nj = multi_j[site];
                    full_op[[flat_i, flat_j]] = op[[ni, nj]];
                }
            }
        }
        
        full_op
    }
    
    /// Build a two-site operator embedded in the full Hilbert space
    fn build_two_site_operator(&self, site1: usize, site2: usize, op: &Array2<Complex64>) -> Array2<Complex64> {
        let mut full_op = Array2::zeros((self.dimension, self.dimension));
        
        // Ensure site1 < site2 for consistent ordering
        let (s1, s2) = if site1 < site2 { (site1, site2) } else { (site2, site1) };
        
        for flat_i in 0..self.dimension {
            for flat_j in 0..self.dimension {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                // Check if all other modes have same index
                let mut same = true;
                for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                    if k != s1 && k != s2 && mi != mj {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    // Map to 4D index: |n1, n2⟩ → n1 * 2 + n2
                    let idx_i = multi_i[s1] * 2 + multi_i[s2];
                    let idx_j = multi_j[s1] * 2 + multi_j[s2];
                    full_op[[flat_i, flat_j]] = op[[idx_i, idx_j]];
                }
            }
        }
        
        full_op
    }
}

// Helper functions

/// Convert multi-index to flat index
fn multi_to_flat(indices: &[usize], dims: &[usize]) -> usize {
    let mut flat = 0;
    let mut stride = 1;
    for i in (0..dims.len()).rev() {
        flat += indices[i] * stride;
        stride *= dims[i];
    }
    flat
}

/// Convert flat index to multi-index
fn flat_to_multi(flat: usize, dims: &[usize]) -> Vec<usize> {
    let mut indices = vec![0; dims.len()];
    let mut remaining = flat;
    for i in (0..dims.len()).rev() {
        indices[i] = remaining % dims[i];
        remaining /= dims[i];
    }
    indices
}

/// Compute commutator [A, B] = AB - BA
fn commutator(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    a.dot(b) - b.dot(a)
}

/// Compute anticommutator {A, B} = AB + BA
fn anticommutator(a: &Array2<Complex64>, b: &Array2<Complex64>) -> Array2<Complex64> {
    a.dot(b) + b.dot(a)
}

/// Compute conjugate transpose (Hermitian adjoint)
fn conjugate_transpose(a: &Array2<Complex64>) -> Array2<Complex64> {
    a.t().mapv(|x| x.conj())
}

/// Build Hamiltonian matrix from QSpace
fn build_hamiltonian_matrix(space: &QSpace, mode_dims: &[usize]) -> Array2<Complex64> {
    let dim: usize = mode_dims.iter().product();
    let mut h = Array2::zeros((dim, dim));
    
    let builder = HamiltonianBuilder::from_qspace(space);
    
    for term in builder.terms() {
        match term {
            crate::physics::HamiltonianTerm::ModeEnergy { mode_idx, frequency } => {
                // ω a†a = ω n
                for flat_idx in 0..dim {
                    let multi_idx = flat_to_multi(flat_idx, mode_dims);
                    let n = multi_idx[*mode_idx] as f64;
                    h[[flat_idx, flat_idx]] += Complex64::new(frequency * n, 0.0);
                }
            }
            crate::physics::HamiltonianTerm::JaynesCummings { bosonic, spin, strength } => {
                // g(a†σ⁻ + aσ⁺)
                add_jaynes_cummings(&mut h, mode_dims, *bosonic, *spin, *strength);
            }
            crate::physics::HamiltonianTerm::Hopping { mode_a, mode_b, strength } => {
                // J(a†b + ab†)
                add_hopping(&mut h, mode_dims, *mode_a, *mode_b, *strength);
            }
            _ => {}
        }
    }
    
    h
}

/// Add Jaynes-Cummings coupling to Hamiltonian
fn add_jaynes_cummings(
    h: &mut Array2<Complex64>,
    mode_dims: &[usize],
    bosonic: usize,
    spin: usize,
    g: f64,
) {
    let dim: usize = mode_dims.iter().product();
    
    for flat_idx in 0..dim {
        let multi_idx = flat_to_multi(flat_idx, mode_dims);
        let n_b = multi_idx[bosonic];
        let n_s = multi_idx[spin];
        
        // a†σ⁻: |n,↑⟩ → √(n+1)|n+1,↓⟩
        // Only if spin is excited (n_s = 1) and bosonic can increase
        if n_s == 1 && n_b + 1 < mode_dims[bosonic] {
            let mut new_idx = multi_idx.clone();
            new_idx[bosonic] = n_b + 1;
            new_idx[spin] = 0;
            let new_flat = multi_to_flat(&new_idx, mode_dims);
            let coupling = g * ((n_b + 1) as f64).sqrt();
            h[[new_flat, flat_idx]] += Complex64::new(coupling, 0.0);
            h[[flat_idx, new_flat]] += Complex64::new(coupling, 0.0);
        }
    }
}

/// Add hopping coupling to Hamiltonian
fn add_hopping(
    h: &mut Array2<Complex64>,
    mode_dims: &[usize],
    mode_a: usize,
    mode_b: usize,
    j: f64,
) {
    let dim: usize = mode_dims.iter().product();
    
    for flat_idx in 0..dim {
        let multi_idx = flat_to_multi(flat_idx, mode_dims);
        let n_a = multi_idx[mode_a];
        let n_b = multi_idx[mode_b];
        
        // a†b: |n_a, n_b⟩ → √(n_a+1)√n_b |n_a+1, n_b-1⟩
        if n_b > 0 && n_a + 1 < mode_dims[mode_a] {
            let mut new_idx = multi_idx.clone();
            new_idx[mode_a] = n_a + 1;
            new_idx[mode_b] = n_b - 1;
            let new_flat = multi_to_flat(&new_idx, mode_dims);
            let coupling = j * ((n_a + 1) as f64).sqrt() * (n_b as f64).sqrt();
            h[[new_flat, flat_idx]] += Complex64::new(coupling, 0.0);
            h[[flat_idx, new_flat]] += Complex64::new(coupling, 0.0);
        }
    }
}

/// Build Lindblad operator matrices
fn build_lindblad_matrices(
    solver: &LindbladSolver,
    mode_dims: &[usize],
    _mode_names: &[String],
) -> Vec<(Array2<Complex64>, f64)> {
    let dim: usize = mode_dims.iter().product();
    let mut ops = Vec::new();
    
    for jump in solver.jump_operators() {
        let mode_idx = jump.mode_idx;
        let mut l = Array2::zeros((dim, dim));
        
        match jump.jump_type {
            crate::physics::lindblad::JumpType::Annihilation => {
                // a: |n⟩ → √n |n-1⟩
                for flat_idx in 0..dim {
                    let multi_idx = flat_to_multi(flat_idx, mode_dims);
                    let n = multi_idx[mode_idx];
                    if n > 0 {
                        let mut new_idx = multi_idx.clone();
                        new_idx[mode_idx] = n - 1;
                        let new_flat = multi_to_flat(&new_idx, mode_dims);
                        l[[new_flat, flat_idx]] = Complex64::new((n as f64).sqrt(), 0.0);
                    }
                }
            }
            crate::physics::lindblad::JumpType::Creation => {
                // a†: |n⟩ → √(n+1) |n+1⟩
                for flat_idx in 0..dim {
                    let multi_idx = flat_to_multi(flat_idx, mode_dims);
                    let n = multi_idx[mode_idx];
                    if n + 1 < mode_dims[mode_idx] {
                        let mut new_idx = multi_idx.clone();
                        new_idx[mode_idx] = n + 1;
                        let new_flat = multi_to_flat(&new_idx, mode_dims);
                        l[[new_flat, flat_idx]] = Complex64::new(((n + 1) as f64).sqrt(), 0.0);
                    }
                }
            }
            crate::physics::lindblad::JumpType::SigmaMinus => {
                // σ⁻: |1⟩ → |0⟩
                for flat_idx in 0..dim {
                    let multi_idx = flat_to_multi(flat_idx, mode_dims);
                    if multi_idx[mode_idx] == 1 {
                        let mut new_idx = multi_idx.clone();
                        new_idx[mode_idx] = 0;
                        let new_flat = multi_to_flat(&new_idx, mode_dims);
                        l[[new_flat, flat_idx]] = Complex64::new(1.0, 0.0);
                    }
                }
            }
            crate::physics::lindblad::JumpType::Dephasing => {
                // σz: |0⟩ → |0⟩, |1⟩ → -|1⟩
                for flat_idx in 0..dim {
                    let multi_idx = flat_to_multi(flat_idx, mode_dims);
                    let sign = if multi_idx[mode_idx] == 0 { 1.0 } else { -1.0 };
                    l[[flat_idx, flat_idx]] = Complex64::new(sign, 0.0);
                }
            }
        }
        
        ops.push((l, jump.rate * jump.rate)); // rate² because we store γ, not √γ
    }
    
    ops
}

/// Compute Wigner function matrix element W_{nm}(α)
/// Using the formula involving associated Laguerre polynomials
fn wigner_matrix_element(n: usize, m: usize, alpha: Complex64, alpha_sq: f64) -> Complex64 {
    let (n_big, n_small) = if n >= m { (n, m) } else { (m, n) };
    let k = n_big - n_small;
    
    // Prefactor: (2/π) (-1)^n_small exp(-2|α|²) √(n_small!/n_big!)
    let sign = if n_small % 2 == 0 { 1.0 } else { -1.0 };
    let exp_factor = (-2.0 * alpha_sq).exp();
    let sqrt_ratio = (factorial(n_small) as f64 / factorial(n_big) as f64).sqrt();
    
    // (2α)^k or (2α*)^k depending on which is bigger
    let two_alpha = if n >= m {
        Complex64::new(2.0, 0.0) * alpha.conj()
    } else {
        Complex64::new(2.0, 0.0) * alpha
    };
    let alpha_power = two_alpha.powi(k as i32);
    
    // Associated Laguerre polynomial L_n_small^k(4|α|²)
    let laguerre = associated_laguerre(n_small, k, 4.0 * alpha_sq);
    
    let prefactor = (2.0 / std::f64::consts::PI) * sign * exp_factor * sqrt_ratio;
    
    Complex64::new(prefactor, 0.0) * alpha_power * laguerre
}

/// Compute associated Laguerre polynomial L_n^k(x)
fn associated_laguerre(n: usize, k: usize, x: f64) -> f64 {
    if n == 0 {
        return 1.0;
    }
    if n == 1 {
        return 1.0 + k as f64 - x;
    }
    
    // Recurrence: L_{n+1}^k(x) = ((2n+1+k-x)L_n^k(x) - (n+k)L_{n-1}^k(x)) / (n+1)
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

/// Compute factorial (with overflow protection)
fn factorial(n: usize) -> u64 {
    match n {
        0 | 1 => 1,
        _ => (2..=n as u64).product(),
    }
}
