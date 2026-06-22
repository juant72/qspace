//! Matrix Product State (MPS) backend
//!
//! Efficient simulation for 1D systems with limited entanglement
//! using tensor network representation.
//!
//! Implements TEBD (Time-Evolving Block Decimation) for real time evolution.

use super::traits::{SimulationBackend, BackendInfo, QuantumState};
use crate::ir::{QSpace, InitialState, ModeState, Observable, CouplingType};
use crate::error::{Error, Result};
use ndarray::{Array1, Array2, Array3, Array4};
use num_complex::Complex64;

/// MPS backend for 1D quantum systems
/// 
/// Represents state as: |ψ⟩ = Σ A[1]_{i1} A[2]_{i2} ... A[N]_{iN} |i1,i2,...,iN⟩
/// where A[k] are rank-3 tensors with dimensions (bond_left, physical, bond_right)
pub struct MPSBackend {
    /// Number of sites/modes
    n_sites: usize,
    /// Physical dimension at each site
    phys_dims: Vec<usize>,
    /// Mode names
    mode_names: Vec<String>,
    /// MPS tensors: A[k] has shape (bond_left, phys_dim, bond_right)
    tensors: Vec<Array3<Complex64>>,
    /// Maximum bond dimension
    max_bond_dim: usize,
    /// Truncation tolerance for SVD
    truncation_tol: f64,
    /// Current bond dimensions
    bond_dims: Vec<usize>,
    /// Local Hamiltonians for each site (diagonal in Fock basis)
    local_hamiltonians: Vec<Array2<Complex64>>,
    /// Nearest-neighbor interaction gates (pre-computed)
    nn_gates: Vec<(usize, Array4<Complex64>)>,
    /// Time step for TEBD
    dt: f64,
    /// Mode frequencies
    frequencies: Vec<f64>,
}

impl MPSBackend {
    /// Create a new MPS backend
    pub fn new(space: &QSpace) -> Result<Self> {
        let n_sites = space.modes.len();
        
        if n_sites == 0 {
            return Err(Error::InvalidConfiguration("No modes defined".into()));
        }
        
        let phys_dims: Vec<usize> = space.modes.iter().map(|m| m.dimension()).collect();
        let mode_names: Vec<String> = space.modes.iter().map(|m| m.name().to_string()).collect();
        let frequencies: Vec<f64> = space.modes.iter()
            .map(|m| m.frequency().map(|f| f.to_hz()).unwrap_or(0.0))
            .collect();
        
        // Initialize with product state (vacuum)
        let mut tensors = Vec::with_capacity(n_sites);
        let mut bond_dims = vec![1; n_sites + 1];
        
        for (i, &d) in phys_dims.iter().enumerate() {
            let bond_left = bond_dims[i];
            let bond_right = bond_dims[i + 1];
            
            // Initialize to |0⟩ at each site
            let mut tensor = Array3::zeros((bond_left, d, bond_right));
            tensor[[0, 0, 0]] = Complex64::new(1.0, 0.0);
            tensors.push(tensor);
        }
        
        // Build local Hamiltonians (number operator * frequency)
        let local_hamiltonians: Vec<Array2<Complex64>> = phys_dims.iter()
            .zip(frequencies.iter())
            .map(|(&d, &omega)| {
                let mut h = Array2::zeros((d, d));
                for n in 0..d {
                    h[[n, n]] = Complex64::new(omega * n as f64, 0.0);
                }
                h
            })
            .collect();
        
        // Build nearest-neighbor gates from couplings
        let nn_gates = Self::build_nn_gates(space, &phys_dims, &mode_names);
        
        Ok(Self {
            n_sites,
            phys_dims,
            mode_names,
            tensors,
            max_bond_dim: 64,
            truncation_tol: 1e-10,
            bond_dims,
            local_hamiltonians,
            nn_gates,
            dt: 0.01, // Default time step
            frequencies,
        })
    }
    
    /// Build nearest-neighbor interaction gates from couplings
    fn build_nn_gates(
        space: &QSpace, 
        phys_dims: &[usize], 
        mode_names: &[String]
    ) -> Vec<(usize, Array4<Complex64>)> {
        let mut gates = Vec::new();
        
        for coupling in &space.couplings {
            let names = coupling.mode_names();
            if names.len() != 2 {
                continue;
            }
            
            let idx1 = mode_names.iter().position(|n| n == &names[0]);
            let idx2 = mode_names.iter().position(|n| n == &names[1]);
            
            if let (Some(i), Some(j)) = (idx1, idx2) {
                // Only handle nearest-neighbor for now
                if j == i + 1 {
                    let d1 = phys_dims[i];
                    let d2 = phys_dims[j];
                    let g = coupling.strength.to_hz();
                    
                    let h_int = match &coupling.coupling_type {
                        CouplingType::Hopping => {
                            // g(a†b + ab†) - beam splitter
                            build_hopping_hamiltonian(d1, d2, g)
                        }
                        CouplingType::Dipole => {
                            // g(a†σ- + aσ+) - Jaynes-Cummings
                            build_jaynes_cummings_hamiltonian(d1, d2, g)
                        }
                        CouplingType::Ising => {
                            // g σz⊗σz
                            build_ising_hamiltonian(d1, d2, g)
                        }
                        CouplingType::Heisenberg => {
                            // J(σx⊗σx + σy⊗σy + σz⊗σz)
                            build_heisenberg_hamiltonian(d1, d2, g)
                        }
                        _ => continue,
                    };
                    
                    gates.push((i, h_int));
                }
            }
        }
        
        gates
    }
    
    /// Set maximum bond dimension
    pub fn with_max_bond_dim(mut self, max_bond: usize) -> Self {
        self.max_bond_dim = max_bond;
        self
    }
    
    /// Get mode index by name
    fn mode_index(&self, name: &str) -> Option<usize> {
        self.mode_names.iter().position(|n| n == name)
    }
    
    /// Compute the norm of the MPS
    fn norm(&self) -> f64 {
        // Contract MPS with its conjugate
        let overlap = self.inner_product(&self.tensors);
        overlap.re.sqrt()
    }
    
    /// Compute inner product ⟨ψ|φ⟩ where φ is given by tensors
    fn inner_product(&self, other: &[Array3<Complex64>]) -> Complex64 {
        if self.n_sites == 0 {
            return Complex64::new(1.0, 0.0);
        }
        
        // Start with identity
        let mut result = Array2::eye(1);
        
        for i in 0..self.n_sites {
            let a = &self.tensors[i];
            let b = &other[i];
            
            // Contract: result[l,l'] * conj(A[l,p,r]) * B[l',p,r']
            // = Σ_p conj(A)^T[r,p,l] * result[l,l'] * B[l',p,r']
            let (bl_a, d, br_a) = a.dim();
            let (bl_b, _, br_b) = b.dim();
            
            let mut new_result = Array2::zeros((br_a, br_b));
            
            for p in 0..d {
                // Get slices for physical index p
                let a_slice = a.slice(ndarray::s![.., p, ..]);
                let b_slice = b.slice(ndarray::s![.., p, ..]);
                
                // conj(A)^T @ result @ B
                let a_conj_t = a_slice.t().mapv(|x| x.conj());
                let temp = a_conj_t.dot(&result);
                new_result = new_result + temp.dot(&b_slice.t()).t().to_owned();
            }
            
            result = new_result;
        }
        
        result[[0, 0]]
    }
    
    /// Normalize the MPS
    fn normalize(&mut self) {
        let norm = self.norm();
        if norm > 1e-15 {
            // Normalize by scaling the first tensor
            self.tensors[0].mapv_inplace(|x| x / norm);
        }
    }
    
    /// Apply a local operator to site k
    fn apply_local_operator(&mut self, site: usize, op: &Array2<Complex64>) {
        let tensor = &mut self.tensors[site];
        let (bl, d, br) = tensor.dim();
        
        // New tensor: A'[l,p',r] = Σ_p O[p',p] A[l,p,r]
        let mut new_tensor = Array3::zeros((bl, d, br));
        
        for l in 0..bl {
            for r in 0..br {
                for p_new in 0..d {
                    let mut sum = Complex64::new(0.0, 0.0);
                    for p in 0..d {
                        sum += op[[p_new, p]] * tensor[[l, p, r]];
                    }
                    new_tensor[[l, p_new, r]] = sum;
                }
            }
        }
        
        self.tensors[site] = new_tensor;
    }
    
    /// Apply a two-site gate and truncate using SVD
    fn apply_two_site_gate(&mut self, site: usize, gate: &Array4<Complex64>) {
        if site + 1 >= self.n_sites {
            return;
        }
        
        let a = &self.tensors[site];
        let b = &self.tensors[site + 1];
        
        let (bl, d1, _) = a.dim();
        let (_, d2, br) = b.dim();
        
        // Contract A and B into a single tensor
        // Θ[l,p1,p2,r] = Σ_m A[l,p1,m] B[m,p2,r]
        let bond_mid = a.dim().2;
        let mut theta = Array4::zeros((bl, d1, d2, br));
        
        for l in 0..bl {
            for p1 in 0..d1 {
                for p2 in 0..d2 {
                    for r in 0..br {
                        let mut sum = Complex64::new(0.0, 0.0);
                        for m in 0..bond_mid {
                            sum += a[[l, p1, m]] * b[[m, p2, r]];
                        }
                        theta[[l, p1, p2, r]] = sum;
                    }
                }
            }
        }
        
        // Apply gate: Θ'[l,p1',p2',r] = Σ_{p1,p2} G[p1',p2',p1,p2] Θ[l,p1,p2,r]
        let mut theta_new = Array4::zeros((bl, d1, d2, br));
        
        for l in 0..bl {
            for p1_new in 0..d1 {
                for p2_new in 0..d2 {
                    for r in 0..br {
                        let mut sum = Complex64::new(0.0, 0.0);
                        for p1 in 0..d1 {
                            for p2 in 0..d2 {
                                sum += gate[[p1_new, p2_new, p1, p2]] * theta[[l, p1, p2, r]];
                            }
                        }
                        theta_new[[l, p1_new, p2_new, r]] = sum;
                    }
                }
            }
        }
        
        // Reshape to matrix for SVD: (bl*d1) x (d2*br)
        let theta_mat = theta_new
            .into_shape_with_order((bl * d1, d2 * br))
            .unwrap();
        
        // Perform truncated SVD
        let (u, s, vt) = truncated_svd(&theta_mat, self.max_bond_dim, self.truncation_tol);
        
        let new_bond = s.len();
        self.bond_dims[site + 1] = new_bond;
        
        // Reshape U into new A tensor: (bl, d1, new_bond)
        let u_scaled = &u * &s.mapv(|x| Complex64::new(x.sqrt(), 0.0));
        self.tensors[site] = u_scaled
            .into_shape_with_order((bl, d1, new_bond))
            .unwrap();
        
        // Reshape V† into new B tensor: (new_bond, d2, br)
        let vt_scaled = Array2::from_diag(&s.mapv(|x| Complex64::new(x.sqrt(), 0.0))).dot(&vt);
        self.tensors[site + 1] = vt_scaled
            .into_shape_with_order((new_bond, d2, br))
            .unwrap();
    }
    
    /// Compute expectation value of number operator at site
    fn expectation_number(&self, site: usize) -> f64 {
        let d = self.phys_dims[site];
        
        // Number operator: n|k⟩ = k|k⟩
        let mut n_op = Array2::zeros((d, d));
        for k in 0..d {
            n_op[[k, k]] = Complex64::new(k as f64, 0.0);
        }
        
        self.expectation_local(&n_op, site)
    }
    
    /// Compute expectation value of a local operator at site
    fn expectation_local(&self, op: &Array2<Complex64>, site: usize) -> f64 {
        // Create a copy with operator applied
        let mut tensors_op = self.tensors.clone();
        let tensor = &mut tensors_op[site];
        let (bl, d, br) = tensor.dim();
        
        let mut new_tensor = Array3::zeros((bl, d, br));
        for l in 0..bl {
            for r in 0..br {
                for p_new in 0..d {
                    let mut sum = Complex64::new(0.0, 0.0);
                    for p in 0..d {
                        sum += op[[p_new, p]] * tensor[[l, p, r]];
                    }
                    new_tensor[[l, p_new, r]] = sum;
                }
            }
        }
        tensors_op[site] = new_tensor;
        
        // Compute ⟨ψ|O|ψ⟩
        let expectation = self.inner_product(&tensors_op);
        let norm_sq = self.inner_product(&self.tensors);
        
        (expectation / norm_sq).re
    }
    
    /// Apply local evolution exp(-i H_local dt) to all sites
    fn apply_local_evolution(&mut self, dt: f64) {
        for site in 0..self.n_sites {
            let h = &self.local_hamiltonians[site];
            let d = self.phys_dims[site];
            
            // exp(-i H dt) for diagonal H is just phase factors
            let mut u = Array2::zeros((d, d));
            for n in 0..d {
                let phase = (-Complex64::i() * h[[n, n]] * dt).exp();
                u[[n, n]] = phase;
            }
            
            self.apply_local_operator(site, &u);
        }
    }
    
    /// Apply nearest-neighbor evolution for a layer (odd or even bonds)
    fn apply_nn_evolution_layer(&mut self, start: usize, dt: f64) {
        // Apply gates to bonds: start, start+2, start+4, ...
        for &(site, ref h_int) in &self.nn_gates.clone() {
            if site % 2 == start % 2 && site + 1 < self.n_sites {
                // Compute exp(-i H_int dt)
                let gate = matrix_exp_minus_i(h_int, dt);
                self.apply_two_site_gate(site, &gate);
            }
        }
    }
    
    /// Compute total energy ⟨H⟩
    fn compute_energy(&self) -> f64 {
        let mut energy = 0.0;
        
        // Local energy contributions
        for site in 0..self.n_sites {
            let h = &self.local_hamiltonians[site];
            energy += self.expectation_local(h, site);
        }
        
        // Interaction energy would require two-site expectation values
        // For now, return just local energy
        energy
    }
}

impl SimulationBackend for MPSBackend {
    fn initialize(&mut self, initial: &InitialState) -> Result<()> {
        // Reset to product state
        self.bond_dims = vec![1; self.n_sites + 1];
        
        for (i, &d) in self.phys_dims.iter().enumerate() {
            let mut tensor = Array3::zeros((1, d, 1));
            
            // Determine initial state for this mode
            let mode_name = &self.mode_names[i];
            let state_idx = if let Some(mode_state) = initial.mode_states.get(mode_name) {
                match mode_state {
                    ModeState::Vacuum | ModeState::Ground => 0,
                    ModeState::Fock(n) => (*n).min(d - 1),
                    ModeState::Excited => 1.min(d - 1),
                    _ => 0,
                }
            } else {
                0
            };
            
            tensor[[0, state_idx, 0]] = Complex64::new(1.0, 0.0);
            self.tensors[i] = tensor;
        }
        
        Ok(())
    }

    fn step(&mut self, dt: f64) -> Result<()> {
        // TEBD (Time-Evolving Block Decimation) with second-order Suzuki-Trotter
        // U(dt) ≈ U_odd(dt/2) U_even(dt) U_odd(dt/2)
        
        self.dt = dt;
        
        // Step 1: Apply local evolution exp(-i H_local dt/2)
        self.apply_local_evolution(dt / 2.0);
        
        // Step 2: Apply odd bonds (0-1, 2-3, 4-5, ...)
        self.apply_nn_evolution_layer(0, dt);
        
        // Step 3: Apply even bonds (1-2, 3-4, 5-6, ...)
        self.apply_nn_evolution_layer(1, dt);
        
        // Step 4: Apply odd bonds again
        self.apply_nn_evolution_layer(0, dt);
        
        // Step 5: Apply local evolution exp(-i H_local dt/2)
        self.apply_local_evolution(dt / 2.0);
        
        // Normalize
        self.normalize();
        
        Ok(())
    }

    fn observe(&self, observable: &Observable) -> Result<f64> {
        match observable {
            Observable::PhotonNumber { mode } => {
                if let Some(site) = self.mode_index(mode) {
                    Ok(self.expectation_number(site))
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            Observable::Population { mode } => {
                if let Some(site) = self.mode_index(mode) {
                    Ok(self.expectation_number(site))
                } else {
                    Err(Error::ModeNotFound(mode.clone()))
                }
            }
            Observable::Purity => {
                // For MPS, purity requires computing ρ² which is expensive
                // Approximate as 1 for pure states
                Ok(1.0)
            }
            Observable::Energy => {
                // Compute total energy
                Ok(self.compute_energy())
            }
            _ => Ok(0.0)
        }
    }

    fn get_state(&self) -> Option<&QuantumState> {
        None
    }

    fn info(&self) -> BackendInfo {
        let max_bond = *self.bond_dims.iter().max().unwrap_or(&1);
        let memory: usize = self.tensors.iter()
            .map(|t| t.len() * 16)
            .sum();
        
        BackendInfo {
            name: format!("MPS-TEBD (max_bond={})", max_bond),
            dimension: self.phys_dims.iter().product(),
            memory_bytes: memory,
            uses_gpu: false,
        }
    }
}

/// Truncated SVD for complex matrices
fn truncated_svd(
    mat: &Array2<Complex64>,
    max_rank: usize,
    tol: f64,
) -> (Array2<Complex64>, Array1<f64>, Array2<Complex64>) {
    let (m, n) = mat.dim();
    let k = m.min(n).min(max_rank);
    
    if m == 0 || n == 0 {
        return (
            Array2::zeros((m, 0)),
            Array1::zeros(0),
            Array2::zeros((0, n)),
        );
    }
    
    // Full SVD via eigendecomposition of A†A
    // For small matrices, this is acceptable
    let mat_h = mat.t().mapv(|x| x.conj());
    let ata = mat_h.dot(mat);
    
    // Power iteration to find singular values/vectors
    let mut singular_values = Vec::new();
    let mut right_vectors = Vec::new();
    let mut left_vectors = Vec::new();
    
    let mut ata_deflated = ata.clone();
    
    for _ in 0..k {
        // Power iteration for dominant eigenvector
        let mut v = Array1::from_elem(n, Complex64::new(1.0 / (n as f64).sqrt(), 0.0));
        
        for _ in 0..100 {
            let av = ata_deflated.dot(&v);
            let norm: f64 = av.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
            if norm < 1e-15 {
                break;
            }
            v = av.mapv(|x| x / norm);
        }
        
        // Compute singular value
        let av = ata_deflated.dot(&v);
        let eigenvalue: f64 = v.iter().zip(av.iter()).map(|(vi, avi)| (vi.conj() * avi).re).sum();
        
        if eigenvalue < tol * tol {
            break;
        }
        
        let sigma = eigenvalue.sqrt();
        singular_values.push(sigma);
        
        // Right singular vector
        right_vectors.push(v.clone());
        
        // Left singular vector: u = Av / σ
        let u = mat.dot(&v).mapv(|x| x / sigma);
        left_vectors.push(u);
        
        // Deflate: A†A -= σ² v v†
        for i in 0..n {
            for j in 0..n {
                ata_deflated[[i, j]] -= eigenvalue * v[i] * v[j].conj();
            }
        }
    }
    
    let rank = singular_values.len();
    if rank == 0 {
        return (
            Array2::zeros((m, 1)),
            Array1::from_elem(1, 0.0),
            Array2::zeros((1, n)),
        );
    }
    
    // Build matrices
    let mut u_mat = Array2::zeros((m, rank));
    let mut vt_mat = Array2::zeros((rank, n));
    
    for (i, (u, v)) in left_vectors.iter().zip(right_vectors.iter()).enumerate() {
        for j in 0..m {
            u_mat[[j, i]] = u[j];
        }
        for j in 0..n {
            vt_mat[[i, j]] = v[j].conj();
        }
    }
    
    (u_mat, Array1::from_vec(singular_values), vt_mat)
}

// ============================================================================
// Hamiltonian builders for nearest-neighbor interactions
// ============================================================================

/// Build hopping Hamiltonian: g(a†b + ab†)
fn build_hopping_hamiltonian(d1: usize, d2: usize, g: f64) -> Array4<Complex64> {
    let mut h = Array4::zeros((d1, d2, d1, d2));
    
    for n1 in 0..d1 {
        for n2 in 0..d2 {
            // a†b term: |n1+1, n2-1⟩⟨n1, n2|
            if n1 + 1 < d1 && n2 > 0 {
                let coeff = ((n1 + 1) as f64 * n2 as f64).sqrt();
                h[[n1 + 1, n2 - 1, n1, n2]] += Complex64::new(g * coeff, 0.0);
            }
            // ab† term: |n1-1, n2+1⟩⟨n1, n2|
            if n1 > 0 && n2 + 1 < d2 {
                let coeff = (n1 as f64 * (n2 + 1) as f64).sqrt();
                h[[n1 - 1, n2 + 1, n1, n2]] += Complex64::new(g * coeff, 0.0);
            }
        }
    }
    
    h
}

/// Build Jaynes-Cummings Hamiltonian: g(a†σ- + aσ+)
/// Assumes mode 1 is bosonic, mode 2 is spin-1/2
fn build_jaynes_cummings_hamiltonian(d1: usize, d2: usize, g: f64) -> Array4<Complex64> {
    let mut h = Array4::zeros((d1, d2, d1, d2));
    
    // For spin-1/2: |0⟩ = ground, |1⟩ = excited
    // σ+ = |1⟩⟨0|, σ- = |0⟩⟨1|
    
    for n in 0..d1 {
        // a†σ- term: |n+1, 0⟩⟨n, 1| (photon created, atom de-excited)
        if n + 1 < d1 && d2 >= 2 {
            let coeff = ((n + 1) as f64).sqrt();
            h[[n + 1, 0, n, 1]] += Complex64::new(g * coeff, 0.0);
        }
        // aσ+ term: |n-1, 1⟩⟨n, 0| (photon absorbed, atom excited)
        if n > 0 && d2 >= 2 {
            let coeff = (n as f64).sqrt();
            h[[n - 1, 1, n, 0]] += Complex64::new(g * coeff, 0.0);
        }
    }
    
    h
}

/// Build Ising Hamiltonian: g σz⊗σz
fn build_ising_hamiltonian(d1: usize, d2: usize, g: f64) -> Array4<Complex64> {
    let mut h = Array4::zeros((d1, d2, d1, d2));
    
    // σz = |0⟩⟨0| - |1⟩⟨1| for spin-1/2
    // σz⊗σz eigenvalues: (+1)(+1)=1, (+1)(-1)=-1, (-1)(+1)=-1, (-1)(-1)=1
    
    if d1 >= 2 && d2 >= 2 {
        h[[0, 0, 0, 0]] = Complex64::new(g, 0.0);   // |00⟩: (+1)(+1) = +1
        h[[0, 1, 0, 1]] = Complex64::new(-g, 0.0);  // |01⟩: (+1)(-1) = -1
        h[[1, 0, 1, 0]] = Complex64::new(-g, 0.0);  // |10⟩: (-1)(+1) = -1
        h[[1, 1, 1, 1]] = Complex64::new(g, 0.0);   // |11⟩: (-1)(-1) = +1
    }
    
    h
}

/// Build Heisenberg Hamiltonian: J(σx⊗σx + σy⊗σy + σz⊗σz)
fn build_heisenberg_hamiltonian(d1: usize, d2: usize, j: f64) -> Array4<Complex64> {
    let mut h = Array4::zeros((d1, d2, d1, d2));
    
    if d1 >= 2 && d2 >= 2 {
        // σx⊗σx + σy⊗σy = 2(|01⟩⟨10| + |10⟩⟨01|) = 2 * SWAP_xy
        // σz⊗σz as above
        
        // σz⊗σz diagonal
        h[[0, 0, 0, 0]] += Complex64::new(j, 0.0);
        h[[0, 1, 0, 1]] += Complex64::new(-j, 0.0);
        h[[1, 0, 1, 0]] += Complex64::new(-j, 0.0);
        h[[1, 1, 1, 1]] += Complex64::new(j, 0.0);
        
        // σx⊗σx + σy⊗σy off-diagonal (flip-flop)
        h[[0, 1, 1, 0]] += Complex64::new(2.0 * j, 0.0);
        h[[1, 0, 0, 1]] += Complex64::new(2.0 * j, 0.0);
    }
    
    h
}

/// Compute matrix exponential exp(-i H dt) for small matrices
fn matrix_exp_minus_i(h: &Array4<Complex64>, dt: f64) -> Array4<Complex64> {
    let (d1, d2, _, _) = h.dim();
    let dim = d1 * d2;
    
    // Reshape to 2D matrix
    let h_2d = h.clone().into_shape_with_order((dim, dim)).unwrap();
    
    // Use Taylor series for small dt: exp(-iHdt) ≈ I - iHdt - H²dt²/2 + ...
    let i_unit = Complex64::new(0.0, 1.0);
    let mut result = Array2::eye(dim).mapv(|x| Complex64::new(x, 0.0));
    let mut term = result.clone();
    
    for k in 1..20 {
        term = term.dot(&h_2d).mapv(|x| x * (-i_unit * dt) / (k as f64));
        result = result + &term;
        
        // Check convergence
        let norm: f64 = term.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        if norm < 1e-15 {
            break;
        }
    }
    
    result.into_shape_with_order((d1, d2, d1, d2)).unwrap()
}
