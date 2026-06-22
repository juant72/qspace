//! Field View - Quantum fields on a lattice
//!
//! This view interprets the substrate as a quantum field theory on a discrete lattice.
//! Useful for condensed matter physics, lattice gauge theories, and QFT simulations.

use crate::substrate::{QuantumSubstrate, QuantumState, Operator, HilbertSpace, Hamiltonian};
use crate::error::{Error, Result};
use super::traits::QuantumView;
use ndarray::{Array1, Array2};
use num_complex::Complex64;

/// Field theory view of the quantum substrate
///
/// Interprets the system as a quantum field on a lattice,
/// with local field operators and spatial structure.
pub struct FieldView {
    substrate: QuantumSubstrate,
    /// Lattice dimensions (e.g., [Lx, Ly] for 2D)
    lattice_dims: Vec<usize>,
    /// Local Hilbert space dimension at each site
    local_dim: usize,
    /// Total number of lattice sites
    n_sites: usize,
}

/// Field operators
#[derive(Clone, Debug)]
pub enum FieldOp {
    /// Creation operator at site: ψ†(x)
    Creation(Vec<usize>),
    /// Annihilation operator at site: ψ(x)
    Annihilation(Vec<usize>),
    /// Number density: n(x) = ψ†(x)ψ(x)
    Density(Vec<usize>),
    /// Hopping: ψ†(x)ψ(y) + h.c.
    Hopping(Vec<usize>, Vec<usize>),
    /// Local potential: V(x) n(x)
    Potential(Vec<usize>, f64),
    /// Interaction: U n(x)(n(x)-1)/2
    Interaction(Vec<usize>, f64),
}

/// Lattice geometry
#[derive(Clone, Debug)]
pub enum LatticeGeometry {
    /// 1D chain with periodic/open boundary
    Chain { length: usize, periodic: bool },
    /// 2D square lattice
    Square { lx: usize, ly: usize, periodic: bool },
    /// 2D honeycomb lattice
    Honeycomb { lx: usize, ly: usize },
    /// Custom adjacency
    Custom { sites: usize, neighbors: Vec<Vec<usize>> },
}

impl FieldView {
    /// Create a new field view on a 1D chain
    pub fn chain(length: usize, local_dim: usize) -> Result<Self> {
        Self::new(vec![length], local_dim)
    }
    
    /// Create a new field view on a 2D square lattice
    pub fn square(lx: usize, ly: usize, local_dim: usize) -> Result<Self> {
        Self::new(vec![lx, ly], local_dim)
    }
    
    /// Create a new field view with given lattice dimensions
    pub fn new(lattice_dims: Vec<usize>, local_dim: usize) -> Result<Self> {
        let n_sites: usize = lattice_dims.iter().product();
        let hilbert_dims = vec![local_dim; n_sites];
        let hilbert = HilbertSpace::new(&hilbert_dims);
        let total_dim = hilbert.dimension();
        
        let substrate = QuantumSubstrate::new(hilbert)
            .with_state(QuantumState::vacuum(total_dim));
        
        Ok(Self {
            substrate,
            lattice_dims,
            local_dim,
            n_sites,
        })
    }
    
    /// Number of lattice sites
    pub fn n_sites(&self) -> usize {
        self.n_sites
    }
    
    /// Lattice dimensions
    pub fn lattice_dims(&self) -> &[usize] {
        &self.lattice_dims
    }
    
    /// Spatial dimension (1D, 2D, 3D, ...)
    pub fn spatial_dim(&self) -> usize {
        self.lattice_dims.len()
    }
    
    /// Convert lattice coordinates to site index
    pub fn coords_to_site(&self, coords: &[usize]) -> usize {
        let mut site = 0;
        let mut stride = 1;
        
        for (i, &c) in coords.iter().enumerate().rev() {
            site += c * stride;
            if i < self.lattice_dims.len() {
                stride *= self.lattice_dims[i];
            }
        }
        
        site
    }
    
    /// Convert site index to lattice coordinates
    pub fn site_to_coords(&self, site: usize) -> Vec<usize> {
        let mut coords = vec![0; self.lattice_dims.len()];
        let mut remaining = site;
        
        for i in (0..self.lattice_dims.len()).rev() {
            coords[i] = remaining % self.lattice_dims[i];
            remaining /= self.lattice_dims[i];
        }
        
        coords
    }
    
    /// Get nearest neighbors of a site (with periodic boundaries)
    pub fn neighbors(&self, site: usize, periodic: bool) -> Vec<usize> {
        let coords = self.site_to_coords(site);
        let mut neighbors = Vec::new();
        
        for dim in 0..self.spatial_dim() {
            // Forward neighbor
            let mut forward = coords.clone();
            if coords[dim] + 1 < self.lattice_dims[dim] {
                forward[dim] = coords[dim] + 1;
                neighbors.push(self.coords_to_site(&forward));
            } else if periodic {
                forward[dim] = 0;
                neighbors.push(self.coords_to_site(&forward));
            }
            
            // Backward neighbor
            let mut backward = coords.clone();
            if coords[dim] > 0 {
                backward[dim] = coords[dim] - 1;
                neighbors.push(self.coords_to_site(&backward));
            } else if periodic {
                backward[dim] = self.lattice_dims[dim] - 1;
                neighbors.push(self.coords_to_site(&backward));
            }
        }
        
        neighbors
    }
    
    /// Get field density ⟨n(x)⟩ at a site
    pub fn density(&self, coords: &[usize]) -> f64 {
        let site = self.coords_to_site(coords);
        let n_op = self.number_operator(site);
        self.substrate.state().expectation(&n_op)
    }
    
    /// Get total particle number ⟨N⟩ = Σ_x ⟨n(x)⟩
    pub fn total_number(&self) -> f64 {
        (0..self.n_sites)
            .map(|site| {
                let n_op = self.number_operator(site);
                self.substrate.state().expectation(&n_op)
            })
            .sum()
    }
    
    /// Get density-density correlation ⟨n(x)n(y)⟩
    pub fn density_correlation(&self, x: &[usize], y: &[usize]) -> f64 {
        let site_x = self.coords_to_site(x);
        let site_y = self.coords_to_site(y);
        
        let n_x = self.number_operator(site_x);
        let n_y = self.number_operator(site_y);
        let n_xy = n_x.mul(&n_y);
        
        self.substrate.state().expectation(&n_xy)
    }
    
    /// Get correlation function G(x,y) = ⟨ψ†(x)ψ(y)⟩
    pub fn green_function(&self, x: &[usize], y: &[usize]) -> Complex64 {
        let site_x = self.coords_to_site(x);
        let site_y = self.coords_to_site(y);
        
        let psi_dag_x = self.creation_operator(site_x);
        let psi_y = self.annihilation_operator(site_y);
        let g = psi_dag_x.mul(&psi_y);
        
        Complex64::new(self.substrate.state().expectation(&g), 0.0)
    }
    
    /// Build tight-binding Hamiltonian: H = -t Σ_{⟨ij⟩} (c†_i c_j + h.c.) + Σ_i μ_i n_i
    pub fn tight_binding(&mut self, t: f64, mu: f64, periodic: bool) -> Result<()> {
        let total_dim = self.substrate.dimension();
        let mut h_matrix = Array2::zeros((total_dim, total_dim));
        
        // Hopping terms
        for site in 0..self.n_sites {
            for &neighbor in &self.neighbors(site, periodic) {
                if neighbor > site { // Avoid double counting
                    let hop = self.hopping_matrix(site, neighbor);
                    h_matrix = h_matrix + hop.mapv(|x| x * Complex64::new(-t, 0.0));
                }
            }
            
            // Chemical potential
            let n = self.number_operator_matrix(site);
            h_matrix = h_matrix + n.mapv(|x| x * Complex64::new(-mu, 0.0));
        }
        
        let hamiltonian = Hamiltonian::new(h_matrix);
        self.substrate = self.substrate.clone().with_hamiltonian(hamiltonian);
        
        Ok(())
    }
    
    /// Build Bose-Hubbard Hamiltonian: H = -t Σ (b†_i b_j + h.c.) + U/2 Σ n_i(n_i-1) - μ Σ n_i
    pub fn bose_hubbard(&mut self, t: f64, u: f64, mu: f64, periodic: bool) -> Result<()> {
        let total_dim = self.substrate.dimension();
        let mut h_matrix = Array2::zeros((total_dim, total_dim));
        
        for site in 0..self.n_sites {
            // Hopping
            for &neighbor in &self.neighbors(site, periodic) {
                if neighbor > site {
                    let hop = self.hopping_matrix(site, neighbor);
                    h_matrix = h_matrix + hop.mapv(|x| x * Complex64::new(-t, 0.0));
                }
            }
            
            // On-site interaction U/2 n(n-1)
            let interaction = self.interaction_matrix(site);
            h_matrix = h_matrix + interaction.mapv(|x| x * Complex64::new(u / 2.0, 0.0));
            
            // Chemical potential
            let n = self.number_operator_matrix(site);
            h_matrix = h_matrix + n.mapv(|x| x * Complex64::new(-mu, 0.0));
        }
        
        let hamiltonian = Hamiltonian::new(h_matrix);
        self.substrate = self.substrate.clone().with_hamiltonian(hamiltonian);
        
        Ok(())
    }
    
    // === Internal helpers ===
    
    fn annihilation_matrix(&self) -> Array2<Complex64> {
        let d = self.local_dim;
        let mut a = Array2::zeros((d, d));
        for n in 1..d {
            a[[n - 1, n]] = Complex64::new((n as f64).sqrt(), 0.0);
        }
        a
    }
    
    fn creation_matrix(&self) -> Array2<Complex64> {
        self.annihilation_matrix().t().mapv(|x| x.conj())
    }
    
    fn number_matrix(&self) -> Array2<Complex64> {
        let d = self.local_dim;
        let mut n = Array2::zeros((d, d));
        for i in 0..d {
            n[[i, i]] = Complex64::new(i as f64, 0.0);
        }
        n
    }
    
    fn annihilation_operator(&self, site: usize) -> Operator {
        let a = self.annihilation_matrix();
        self.embed_local_operator(&a, site)
    }
    
    fn creation_operator(&self, site: usize) -> Operator {
        let a_dag = self.creation_matrix();
        self.embed_local_operator(&a_dag, site)
    }
    
    fn number_operator(&self, site: usize) -> Operator {
        let n = self.number_matrix();
        self.embed_local_operator(&n, site)
    }
    
    fn number_operator_matrix(&self, site: usize) -> Array2<Complex64> {
        self.number_operator(site).matrix.clone()
    }
    
    fn hopping_matrix(&self, site_i: usize, site_j: usize) -> Array2<Complex64> {
        // c†_i c_j + c†_j c_i
        let c_dag_i = self.creation_operator(site_i);
        let c_j = self.annihilation_operator(site_j);
        let c_dag_j = self.creation_operator(site_j);
        let c_i = self.annihilation_operator(site_i);
        
        let hop1 = c_dag_i.mul(&c_j);
        let hop2 = c_dag_j.mul(&c_i);
        
        &hop1.matrix + &hop2.matrix
    }
    
    fn interaction_matrix(&self, site: usize) -> Array2<Complex64> {
        // n(n-1) = n² - n
        let n = self.number_operator(site);
        let n_sq = n.mul(&n);
        
        &n_sq.matrix - &n.matrix
    }
    
    fn embed_local_operator(&self, op: &Array2<Complex64>, site: usize) -> Operator {
        let total_dim = self.substrate.dimension();
        let mut full = Array2::zeros((total_dim, total_dim));
        
        for i in 0..total_dim {
            for j in 0..total_dim {
                let mi = self.flat_to_multi(i);
                let mj = self.flat_to_multi(j);
                
                // Check if all sites except `site` match
                let mut same = true;
                for (k, (&a, &b)) in mi.iter().zip(mj.iter()).enumerate() {
                    if k != site && a != b {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    full[[i, j]] = op[[mi[site], mj[site]]];
                }
            }
        }
        
        Operator::new(full)
    }
    
    fn flat_to_multi(&self, flat: usize) -> Vec<usize> {
        let mut indices = vec![0; self.n_sites];
        let mut remaining = flat;
        for i in (0..self.n_sites).rev() {
            indices[i] = remaining % self.local_dim;
            remaining /= self.local_dim;
        }
        indices
    }
}

impl QuantumView for FieldView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        let dims = substrate.hilbert().subsystem_dims();
        
        if dims.is_empty() {
            return Err(Error::InvalidConfiguration("Empty Hilbert space".into()));
        }
        
        let local_dim = dims[0];
        if !dims.iter().all(|&d| d == local_dim) {
            return Err(Error::InvalidConfiguration(
                "Field view requires homogeneous local dimensions".into()
            ));
        }
        
        let n_sites = dims.len();
        
        Ok(Self {
            substrate,
            lattice_dims: vec![n_sites], // Default to 1D
            local_dim,
            n_sites,
        })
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
        "Quantum Field (Lattice)"
    }
    
    fn is_compatible(substrate: &QuantumSubstrate) -> bool {
        substrate.hilbert().is_homogeneous()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_chain() {
        let view = FieldView::chain(4, 3).unwrap();
        assert_eq!(view.n_sites(), 4);
        assert_eq!(view.spatial_dim(), 1);
    }
    
    #[test]
    fn test_create_square() {
        let view = FieldView::square(3, 3, 2).unwrap();
        assert_eq!(view.n_sites(), 9);
        assert_eq!(view.spatial_dim(), 2);
    }
    
    #[test]
    fn test_coords_conversion() {
        let view = FieldView::square(3, 4, 2).unwrap();
        
        // Site 0 should be (0, 0)
        assert_eq!(view.site_to_coords(0), vec![0, 0]);
        
        // Round-trip
        for site in 0..12 {
            let coords = view.site_to_coords(site);
            assert_eq!(view.coords_to_site(&coords), site);
        }
    }
    
    #[test]
    fn test_neighbors_1d() {
        let view = FieldView::chain(5, 2).unwrap();
        
        // Middle site should have 2 neighbors
        let neighbors = view.neighbors(2, false);
        assert_eq!(neighbors.len(), 2);
        assert!(neighbors.contains(&1));
        assert!(neighbors.contains(&3));
    }
    
    #[test]
    fn test_vacuum_density() {
        let view = FieldView::chain(3, 4).unwrap();
        
        // Vacuum should have zero density everywhere
        for site in 0..3 {
            let coords = view.site_to_coords(site);
            let density = view.density(&coords);
            assert!(density < 0.01, "Vacuum density at site {} = {}", site, density);
        }
    }
}
