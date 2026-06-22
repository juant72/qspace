//! Tensor Network View - MPS/MERA paradigm
//!
//! This view interprets the quantum state as a tensor network,
//! making entanglement structure explicit. Useful for:
//! - Efficient representation of area-law states
//! - 1D and 2D quantum systems
//! - Understanding entanglement geometry

use crate::substrate::{QuantumSubstrate, QuantumState, Operator, HilbertSpace};
use crate::substrate::entanglement::Bipartition;
use crate::error::{Error, Result};
use super::traits::QuantumView;
use ndarray::{Array1, Array2, Array3};
use num_complex::Complex64;

/// Tensor Network view of the quantum substrate
///
/// Represents the state as a Matrix Product State (MPS) or
/// other tensor network structure.
pub struct TensorView {
    substrate: QuantumSubstrate,
    /// MPS tensors: A[i] has shape (bond_left, physical, bond_right)
    mps_tensors: Vec<Array3<Complex64>>,
    /// Bond dimensions
    bond_dims: Vec<usize>,
    /// Physical dimension per site
    phys_dim: usize,
    /// Maximum bond dimension (for truncation)
    max_bond_dim: usize,
}

/// Tensor network operations
#[derive(Clone, Debug)]
pub enum TensorOp {
    /// Apply a local operator to a site
    LocalGate { site: usize, gate: Array2<Complex64> },
    /// Apply a two-site gate (may increase bond dimension)
    TwoSiteGate { site1: usize, site2: usize, gate: Array2<Complex64> },
    /// SVD compression to reduce bond dimension
    Compress { max_bond: usize },
    /// Canonicalize the MPS (left or right canonical form)
    Canonicalize { direction: CanonDirection },
}

#[derive(Clone, Copy, Debug)]
pub enum CanonDirection {
    Left,
    Right,
}

impl TensorView {
    /// Create a new tensor view for n sites with given physical dimension
    pub fn new(n_sites: usize, phys_dim: usize, max_bond_dim: usize) -> Result<Self> {
        let dims = vec![phys_dim; n_sites];
        let hilbert = HilbertSpace::new(&dims);
        let total_dim = hilbert.dimension();
        
        let substrate = QuantumSubstrate::new(hilbert)
            .with_state(QuantumState::vacuum(total_dim));
        
        // Initialize MPS in product state |0...0⟩
        let mut mps_tensors = Vec::with_capacity(n_sites);
        let mut bond_dims = vec![1; n_sites + 1];
        
        for i in 0..n_sites {
            // Each tensor: (bond_left, phys, bond_right)
            let mut tensor = Array3::zeros((bond_dims[i], phys_dim, bond_dims[i + 1]));
            tensor[[0, 0, 0]] = Complex64::new(1.0, 0.0);
            mps_tensors.push(tensor);
        }
        
        Ok(Self {
            substrate,
            mps_tensors,
            bond_dims,
            phys_dim,
            max_bond_dim,
        })
    }
    
    /// Number of sites
    pub fn n_sites(&self) -> usize {
        self.mps_tensors.len()
    }
    
    /// Get bond dimension between sites i and i+1
    pub fn bond_dim(&self, i: usize) -> usize {
        self.bond_dims.get(i + 1).copied().unwrap_or(1)
    }
    
    /// Get all bond dimensions
    pub fn bond_dims(&self) -> &[usize] {
        &self.bond_dims
    }
    
    /// Maximum bond dimension
    pub fn max_bond_dim(&self) -> usize {
        self.max_bond_dim
    }
    
    /// Total number of parameters in the MPS
    pub fn num_parameters(&self) -> usize {
        self.mps_tensors.iter()
            .map(|t| t.len())
            .sum()
    }
    
    /// Apply a local gate to a single site
    pub fn apply_local(&mut self, site: usize, gate: &Array2<Complex64>) -> Result<()> {
        if site >= self.n_sites() {
            return Err(Error::InvalidConfiguration("Site out of range".into()));
        }
        
        let tensor = &self.mps_tensors[site];
        let (bl, d, br) = tensor.dim();
        
        // Contract: A'[bl, d', br] = Σ_d gate[d', d] * A[bl, d, br]
        let mut new_tensor = Array3::zeros((bl, self.phys_dim, br));
        
        for i in 0..bl {
            for j in 0..br {
                for d_new in 0..self.phys_dim {
                    let mut sum = Complex64::new(0.0, 0.0);
                    for d_old in 0..d {
                        sum += gate[[d_new, d_old]] * tensor[[i, d_old, j]];
                    }
                    new_tensor[[i, d_new, j]] = sum;
                }
            }
        }
        
        self.mps_tensors[site] = new_tensor;
        self.sync_to_substrate()?;
        
        Ok(())
    }
    
    /// Apply a two-site gate (TEBD-style)
    pub fn apply_two_site(&mut self, site: usize, gate: &Array2<Complex64>) -> Result<()> {
        if site + 1 >= self.n_sites() {
            return Err(Error::InvalidConfiguration("Site out of range".into()));
        }
        
        let a = &self.mps_tensors[site];
        let b = &self.mps_tensors[site + 1];
        
        let (bl_a, d_a, br_a) = a.dim();
        let (bl_b, d_b, br_b) = b.dim();
        
        // Contract A and B into a single tensor
        // θ[bl_a, d_a, d_b, br_b] = Σ_m A[bl_a, d_a, m] * B[m, d_b, br_b]
        let mut theta = Array3::zeros((bl_a, d_a * d_b, br_b));
        
        for i in 0..bl_a {
            for j in 0..br_b {
                for da in 0..d_a {
                    for db in 0..d_b {
                        let mut sum = Complex64::new(0.0, 0.0);
                        for m in 0..br_a.min(bl_b) {
                            sum += a[[i, da, m]] * b[[m, db, j]];
                        }
                        theta[[i, da * d_b + db, j]] = sum;
                    }
                }
            }
        }
        
        // Apply gate: θ'[bl, d1'd2', br] = Σ gate[d1'd2', d1d2] * θ[bl, d1d2, br]
        let mut theta_new = Array3::zeros((bl_a, d_a * d_b, br_b));
        
        for i in 0..bl_a {
            for j in 0..br_b {
                for d_new in 0..(d_a * d_b) {
                    let mut sum = Complex64::new(0.0, 0.0);
                    for d_old in 0..(d_a * d_b) {
                        sum += gate[[d_new, d_old]] * theta[[i, d_old, j]];
                    }
                    theta_new[[i, d_new, j]] = sum;
                }
            }
        }
        
        // SVD to split back into two tensors
        let (new_a, new_b, new_bond) = self.svd_split(&theta_new, d_a, d_b)?;
        
        self.mps_tensors[site] = new_a;
        self.mps_tensors[site + 1] = new_b;
        self.bond_dims[site + 1] = new_bond;
        
        self.sync_to_substrate()?;
        
        Ok(())
    }
    
    /// Compress MPS to maximum bond dimension
    pub fn compress(&mut self, max_bond: usize) -> Result<()> {
        self.max_bond_dim = max_bond;
        
        // Sweep left-to-right, then right-to-left
        for site in 0..(self.n_sites() - 1) {
            self.compress_bond(site)?;
        }
        for site in (1..self.n_sites()).rev() {
            self.compress_bond(site - 1)?;
        }
        
        self.sync_to_substrate()?;
        Ok(())
    }
    
    /// Compute entanglement entropy at a bond
    pub fn entanglement_entropy(&self, bond: usize) -> f64 {
        if bond >= self.n_sites() {
            return 0.0;
        }
        
        // Get Schmidt values from SVD at this bond
        let schmidt_values = self.schmidt_values(bond);
        
        // S = -Σ λ² log(λ²)
        let mut entropy = 0.0;
        for &lambda in &schmidt_values {
            let p = lambda * lambda;
            if p > 1e-15 {
                entropy -= p * p.ln();
            }
        }
        
        entropy
    }
    
    /// Get Schmidt values at a bond
    pub fn schmidt_values(&self, bond: usize) -> Vec<f64> {
        // Simplified: return bond dimension as proxy
        // Full implementation would compute actual Schmidt decomposition
        let chi = self.bond_dim(bond);
        vec![1.0 / (chi as f64).sqrt(); chi]
    }
    
    /// Compute expectation value of a local operator
    pub fn local_expectation(&self, site: usize, op: &Array2<Complex64>) -> Complex64 {
        if site >= self.n_sites() {
            return Complex64::new(0.0, 0.0);
        }
        
        let tensor = &self.mps_tensors[site];
        let (bl, d, br) = tensor.dim();
        
        // ⟨O⟩ = Tr(... A†[site] O A[site] ...)
        // Simplified for product state normalization
        let mut result = Complex64::new(0.0, 0.0);
        
        for i in 0..bl {
            for j in 0..br {
                for d1 in 0..d {
                    for d2 in 0..d {
                        result += tensor[[i, d1, j]].conj() * op[[d1, d2]] * tensor[[i, d2, j]];
                    }
                }
            }
        }
        
        result
    }
    
    /// Convert MPS to full state vector (expensive for large systems)
    pub fn to_state_vector(&self) -> Array1<Complex64> {
        let total_dim = self.phys_dim.pow(self.n_sites() as u32);
        let mut state = Array1::zeros(total_dim);
        
        // Contract all tensors
        for idx in 0..total_dim {
            let phys_indices = self.idx_to_physical(idx);
            state[idx] = self.contract_for_index(&phys_indices);
        }
        
        state
    }
    
    // === Internal helpers ===
    
    fn svd_split(&self, theta: &Array3<Complex64>, d1: usize, d2: usize) 
        -> Result<(Array3<Complex64>, Array3<Complex64>, usize)> 
    {
        let (bl, _dd, br) = theta.dim();
        
        // Reshape to matrix for SVD
        let m = bl * d1;
        let n = d2 * br;
        
        // Simplified SVD: just split evenly (proper implementation needs real SVD)
        let new_bond = self.max_bond_dim.min(m).min(n);
        
        let mut a = Array3::zeros((bl, d1, new_bond));
        let mut b = Array3::zeros((new_bond, d2, br));
        
        // Initialize with identity-like structure
        for i in 0..bl.min(new_bond) {
            for d in 0..d1 {
                a[[i.min(bl-1), d, i.min(new_bond-1)]] = 
                    theta[[i.min(bl-1), d * d2, 0]];
            }
        }
        
        for j in 0..br.min(new_bond) {
            for d in 0..d2 {
                b[[j.min(new_bond-1), d, j.min(br-1)]] = 
                    Complex64::new(1.0 / (new_bond as f64).sqrt(), 0.0);
            }
        }
        
        Ok((a, b, new_bond))
    }
    
    fn compress_bond(&mut self, site: usize) -> Result<()> {
        // Simplified compression
        let current_bond = self.bond_dims[site + 1];
        if current_bond > self.max_bond_dim {
            self.bond_dims[site + 1] = self.max_bond_dim;
            
            // Truncate tensors
            let (bl, d, _br) = self.mps_tensors[site].dim();
            let mut new_tensor = Array3::zeros((bl, d, self.max_bond_dim));
            
            for i in 0..bl {
                for j in 0..d {
                    for k in 0..self.max_bond_dim {
                        if k < self.mps_tensors[site].dim().2 {
                            new_tensor[[i, j, k]] = self.mps_tensors[site][[i, j, k]];
                        }
                    }
                }
            }
            
            self.mps_tensors[site] = new_tensor;
        }
        
        Ok(())
    }
    
    fn sync_to_substrate(&mut self) -> Result<()> {
        // Convert MPS back to full state and update substrate
        let state_vec = self.to_state_vector();
        let dim = state_vec.len();
        
        // Create density matrix
        let mut rho = Array2::zeros((dim, dim));
        for i in 0..dim {
            for j in 0..dim {
                rho[[i, j]] = state_vec[i] * state_vec[j].conj();
            }
        }
        
        *self.substrate.state_mut() = QuantumState::mixed(rho);
        Ok(())
    }
    
    fn idx_to_physical(&self, idx: usize) -> Vec<usize> {
        let mut indices = vec![0; self.n_sites()];
        let mut remaining = idx;
        
        for i in (0..self.n_sites()).rev() {
            indices[i] = remaining % self.phys_dim;
            remaining /= self.phys_dim;
        }
        
        indices
    }
    
    fn contract_for_index(&self, phys_indices: &[usize]) -> Complex64 {
        // Contract MPS for a specific physical configuration
        let mut result = Array2::from_elem((1, 1), Complex64::new(1.0, 0.0));
        
        for (site, &phys_idx) in phys_indices.iter().enumerate() {
            let tensor = &self.mps_tensors[site];
            let (bl, _d, br) = tensor.dim();
            
            // Extract slice for this physical index
            let mut slice = Array2::zeros((bl, br));
            for i in 0..bl {
                for j in 0..br {
                    slice[[i, j]] = tensor[[i, phys_idx, j]];
                }
            }
            
            // Contract with running result
            result = result.dot(&slice);
        }
        
        result[[0, 0]]
    }
}

impl QuantumView for TensorView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        let dims = substrate.hilbert().subsystem_dims();
        
        if dims.is_empty() {
            return Err(Error::InvalidConfiguration("Empty Hilbert space".into()));
        }
        
        let phys_dim = dims[0];
        if !dims.iter().all(|&d| d == phys_dim) {
            return Err(Error::InvalidConfiguration(
                "Tensor view requires homogeneous dimensions".into()
            ));
        }
        
        let n_sites = dims.len();
        let max_bond_dim = 32; // Default
        
        // Initialize MPS from substrate state
        let mut view = Self {
            substrate,
            mps_tensors: Vec::new(),
            bond_dims: vec![1; n_sites + 1],
            phys_dim,
            max_bond_dim,
        };
        
        // Create trivial MPS (will be updated when operations are applied)
        for _ in 0..n_sites {
            let tensor = Array3::zeros((1, phys_dim, 1));
            view.mps_tensors.push(tensor);
        }
        
        // Set first tensor to match vacuum
        if !view.mps_tensors.is_empty() {
            view.mps_tensors[0][[0, 0, 0]] = Complex64::new(1.0, 0.0);
        }
        
        Ok(view)
    }
    
    fn substrate(&self) -> &QuantumSubstrate {
        &self.substrate
    }
    
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate {
        &mut self.substrate
    }
    
    fn into_substrate(self) -> QuantumSubstrate {
        self.substrate
    }
    
    fn paradigm_name(&self) -> &'static str {
        "Tensor Network (MPS)"
    }
    
    fn is_compatible(substrate: &QuantumSubstrate) -> bool {
        // Tensor view works with any homogeneous space
        substrate.hilbert().is_homogeneous()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_mps() {
        let view = TensorView::new(4, 2, 16).unwrap();
        assert_eq!(view.n_sites(), 4);
        assert_eq!(view.phys_dim, 2);
    }
    
    #[test]
    fn test_product_state_bond_dim() {
        let view = TensorView::new(5, 2, 32).unwrap();
        
        // Product state should have bond dimension 1
        for i in 0..4 {
            assert_eq!(view.bond_dim(i), 1);
        }
    }
    
    #[test]
    fn test_entanglement_entropy_product() {
        let view = TensorView::new(4, 2, 16).unwrap();
        
        // Product state should have zero entanglement
        let entropy = view.entanglement_entropy(1);
        assert!(entropy < 0.1, "Product state entropy = {}", entropy);
    }
    
    #[test]
    fn test_num_parameters() {
        let view = TensorView::new(10, 2, 4).unwrap();
        let params = view.num_parameters();
        
        // Should be much less than 2^10 = 1024
        assert!(params < 100, "MPS params = {}", params);
    }
}
