//! Topological Quantum States and Models
//!
//! Implements topological phases of matter:
//! - Toric Code (2D topological order)
//! - Kitaev Chain (1D topological superconductor)
//! - Topological invariants (Chern number, winding number)

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use std::f64::consts::PI;

/// Kitaev chain: 1D topological superconductor
/// H = -μ Σ c†_i c_i - t Σ (c†_i c_{i+1} + h.c.) + Δ Σ (c_i c_{i+1} + h.c.)
/// 
/// Topological phase: |Δ| > 0 and |μ| < 2t
/// Trivial phase: |μ| > 2t
#[derive(Clone, Debug)]
pub struct KitaevChain {
    /// Number of sites
    pub n_sites: usize,
    /// Chemical potential μ
    pub mu: f64,
    /// Hopping amplitude t
    pub t: f64,
    /// Superconducting gap Δ
    pub delta: f64,
    /// Boundary conditions (true = periodic)
    pub periodic: bool,
}

impl KitaevChain {
    pub fn new(n_sites: usize, mu: f64, t: f64, delta: f64) -> Self {
        Self {
            n_sites,
            mu,
            t,
            delta,
            periodic: false,
        }
    }

    /// Check if in topological phase
    pub fn is_topological(&self) -> bool {
        self.delta.abs() > 1e-10 && self.mu.abs() < 2.0 * self.t
    }

    /// Build the BdG Hamiltonian in Nambu basis (c, c†)
    pub fn bdg_hamiltonian(&self) -> Array2<Complex64> {
        let n = self.n_sites;
        let dim = 2 * n;  // Nambu doubling
        let mut h = Array2::zeros((dim, dim));

        for i in 0..n {
            // On-site: -μ c†c = -μ/2 (1 - τz) in Nambu
            h[[i, i]] = Complex64::new(-self.mu / 2.0, 0.0);
            h[[n + i, n + i]] = Complex64::new(self.mu / 2.0, 0.0);

            // Hopping and pairing
            let j = (i + 1) % n;
            if j > i || self.periodic {
                // Hopping: -t (c†_i c_j + h.c.)
                h[[i, j]] = Complex64::new(-self.t, 0.0);
                h[[j, i]] = Complex64::new(-self.t, 0.0);
                h[[n + i, n + j]] = Complex64::new(self.t, 0.0);
                h[[n + j, n + i]] = Complex64::new(self.t, 0.0);

                // Pairing: Δ (c_i c_j + h.c.)
                h[[i, n + j]] = Complex64::new(self.delta, 0.0);
                h[[n + j, i]] = Complex64::new(self.delta, 0.0);
                h[[j, n + i]] = Complex64::new(-self.delta, 0.0);
                h[[n + i, j]] = Complex64::new(-self.delta, 0.0);
            }
        }

        h
    }

    /// Compute the winding number (topological invariant)
    /// W = (1/2π) ∫ dk d(arg(h(k)))/dk
    pub fn winding_number(&self) -> i32 {
        let n_k = 1000;
        let mut winding = 0.0;

        for i in 0..n_k {
            let k = 2.0 * PI * i as f64 / n_k as f64;
            let k_next = 2.0 * PI * (i + 1) as f64 / n_k as f64;

            // h(k) = (ε(k), Δ(k)) where
            // ε(k) = -μ - 2t cos(k)
            // Δ(k) = 2Δ sin(k)
            let eps_k = -self.mu - 2.0 * self.t * k.cos();
            let delta_k = 2.0 * self.delta * k.sin();

            let eps_next = -self.mu - 2.0 * self.t * k_next.cos();
            let delta_next = 2.0 * self.delta * k_next.sin();

            // Phase angle
            let theta = delta_k.atan2(eps_k);
            let theta_next = delta_next.atan2(eps_next);

            // Unwrap phase
            let mut dtheta = theta_next - theta;
            if dtheta > PI {
                dtheta -= 2.0 * PI;
            }
            if dtheta < -PI {
                dtheta += 2.0 * PI;
            }

            winding += dtheta;
        }

        (winding / (2.0 * PI)).round() as i32
    }

    /// Find Majorana zero modes (edge states in topological phase)
    pub fn majorana_modes(&self) -> Option<(Array1<Complex64>, Array1<Complex64>)> {
        if !self.is_topological() || self.periodic {
            return None;
        }

        let h = self.bdg_hamiltonian();
        let n = self.n_sites;

        // Find eigenvectors with eigenvalue ≈ 0
        // Simplified: construct Majorana operators at edges
        // γ_L = c_1 + c†_1, γ_R = i(c_N - c†_N)

        let mut gamma_l = Array1::zeros(2 * n);
        let mut gamma_r = Array1::zeros(2 * n);

        // Left Majorana (localized at site 0)
        gamma_l[0] = Complex64::new(1.0, 0.0);
        gamma_l[n] = Complex64::new(1.0, 0.0);

        // Right Majorana (localized at site N-1)
        gamma_r[n - 1] = Complex64::new(0.0, 1.0);
        gamma_r[2 * n - 1] = Complex64::new(0.0, -1.0);

        // Normalize
        let norm_l: f64 = gamma_l.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        let norm_r: f64 = gamma_r.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();

        gamma_l.mapv_inplace(|x| x / Complex64::new(norm_l, 0.0));
        gamma_r.mapv_inplace(|x| x / Complex64::new(norm_r, 0.0));

        Some((gamma_l, gamma_r))
    }
}

/// Toric Code: 2D topological order on a square lattice
/// H = -Σ_v A_v - Σ_p B_p
/// where A_v = Π_{e∈v} σ^x_e (vertex/star operator)
///       B_p = Π_{e∈p} σ^z_e (plaquette operator)
#[derive(Clone, Debug)]
pub struct ToricCode {
    /// Lattice size (Lx × Ly)
    pub lx: usize,
    pub ly: usize,
    /// Number of qubits (edges)
    pub n_qubits: usize,
}

impl ToricCode {
    pub fn new(lx: usize, ly: usize) -> Self {
        // On a torus: n_edges = 2 * Lx * Ly
        let n_qubits = 2 * lx * ly;
        Self { lx, ly, n_qubits }
    }

    /// Get edge index from position and direction
    fn edge_index(&self, x: usize, y: usize, horizontal: bool) -> usize {
        let x = x % self.lx;
        let y = y % self.ly;
        if horizontal {
            y * self.lx + x
        } else {
            self.lx * self.ly + y * self.lx + x
        }
    }

    /// Get edges around a vertex (star operator)
    pub fn vertex_edges(&self, x: usize, y: usize) -> Vec<usize> {
        vec![
            self.edge_index(x, y, true),           // right
            self.edge_index(x, y, false),          // up
            self.edge_index((x + self.lx - 1) % self.lx, y, true),  // left
            self.edge_index(x, (y + self.ly - 1) % self.ly, false), // down
        ]
    }

    /// Get edges around a plaquette
    pub fn plaquette_edges(&self, x: usize, y: usize) -> Vec<usize> {
        vec![
            self.edge_index(x, y, true),           // bottom
            self.edge_index(x, y, false),          // left
            self.edge_index(x, (y + 1) % self.ly, true),  // top
            self.edge_index((x + 1) % self.lx, y, false), // right
        ]
    }

    /// Build vertex (star) operator A_v as a matrix
    pub fn vertex_operator(&self, x: usize, y: usize) -> Array2<Complex64> {
        let edges = self.vertex_edges(x, y);
        self.pauli_product(&edges, true)  // Product of σ^x
    }

    /// Build plaquette operator B_p as a matrix
    pub fn plaquette_operator(&self, x: usize, y: usize) -> Array2<Complex64> {
        let edges = self.plaquette_edges(x, y);
        self.pauli_product(&edges, false)  // Product of σ^z
    }

    /// Build product of Pauli operators on specified qubits
    fn pauli_product(&self, qubits: &[usize], is_x: bool) -> Array2<Complex64> {
        let dim = 1 << self.n_qubits;
        let mut op = Array2::eye(dim).mapv(|x: f64| Complex64::new(x, 0.0));

        for &q in qubits {
            let single_op = if is_x {
                self.single_qubit_x(q)
            } else {
                self.single_qubit_z(q)
            };
            op = op.dot(&single_op);
        }

        op
    }

    /// Single-qubit X operator on qubit q
    fn single_qubit_x(&self, q: usize) -> Array2<Complex64> {
        let dim = 1 << self.n_qubits;
        let mut op = Array2::zeros((dim, dim));

        for i in 0..dim {
            let j = i ^ (1 << q);  // Flip bit q
            op[[i, j]] = Complex64::new(1.0, 0.0);
        }

        op
    }

    /// Single-qubit Z operator on qubit q
    fn single_qubit_z(&self, q: usize) -> Array2<Complex64> {
        let dim = 1 << self.n_qubits;
        let mut op = Array2::zeros((dim, dim));

        for i in 0..dim {
            let bit = (i >> q) & 1;
            let sign = if bit == 0 { 1.0 } else { -1.0 };
            op[[i, i]] = Complex64::new(sign, 0.0);
        }

        op
    }

    /// Ground state degeneracy on torus = 4
    pub fn ground_state_degeneracy(&self) -> usize {
        4  // 2^(2g) where g=1 for torus
    }

    /// Build the full Hamiltonian (for small systems only)
    pub fn hamiltonian(&self) -> Array2<Complex64> {
        let dim = 1 << self.n_qubits;
        let mut h = Array2::zeros((dim, dim));

        // Sum over vertices
        for x in 0..self.lx {
            for y in 0..self.ly {
                let a_v = self.vertex_operator(x, y);
                h = &h - &a_v;
            }
        }

        // Sum over plaquettes
        for x in 0..self.lx {
            for y in 0..self.ly {
                let b_p = self.plaquette_operator(x, y);
                h = &h - &b_p;
            }
        }

        h
    }

    /// Check if a state is in the ground space (all stabilizers = +1)
    pub fn is_ground_state(&self, state: &Array1<Complex64>) -> bool {
        // Check all vertex operators
        for x in 0..self.lx {
            for y in 0..self.ly {
                let a_v = self.vertex_operator(x, y);
                let a_v_state = a_v.dot(state);
                
                // Should be eigenvalue +1
                let overlap: Complex64 = state.iter().zip(a_v_state.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                if (overlap.re - 1.0).abs() > 0.01 {
                    return false;
                }
            }
        }

        // Check all plaquette operators
        for x in 0..self.lx {
            for y in 0..self.ly {
                let b_p = self.plaquette_operator(x, y);
                let b_p_state = b_p.dot(state);
                
                let overlap: Complex64 = state.iter().zip(b_p_state.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                if (overlap.re - 1.0).abs() > 0.01 {
                    return false;
                }
            }
        }

        true
    }
}

/// Compute Chern number for a 2D band structure
/// C = (1/2π) ∫∫ F dk_x dk_y
/// where F is the Berry curvature
pub struct ChernNumber;

impl ChernNumber {
    /// Compute Chern number from Bloch Hamiltonian H(k)
    /// hamiltonian_fn: (kx, ky) -> H(k) as 2x2 matrix
    pub fn compute<F>(hamiltonian_fn: F, n_k: usize) -> f64
    where
        F: Fn(f64, f64) -> Array2<Complex64>,
    {
        let dk = 2.0 * PI / n_k as f64;
        let mut chern = 0.0;

        for i in 0..n_k {
            for j in 0..n_k {
                let kx = i as f64 * dk;
                let ky = j as f64 * dk;

                // Get ground state at four corners of plaquette
                let u_00 = Self::ground_state(&hamiltonian_fn(kx, ky));
                let u_10 = Self::ground_state(&hamiltonian_fn(kx + dk, ky));
                let u_01 = Self::ground_state(&hamiltonian_fn(kx, ky + dk));
                let u_11 = Self::ground_state(&hamiltonian_fn(kx + dk, ky + dk));

                // Berry phase around plaquette
                let u_01_10: Complex64 = u_00.iter().zip(u_10.iter())
                    .map(|(a, b)| a.conj() * b).sum();
                let u_10_11: Complex64 = u_10.iter().zip(u_11.iter())
                    .map(|(a, b)| a.conj() * b).sum();
                let u_11_01: Complex64 = u_11.iter().zip(u_01.iter())
                    .map(|(a, b)| a.conj() * b).sum();
                let u_01_00: Complex64 = u_01.iter().zip(u_00.iter())
                    .map(|(a, b)| a.conj() * b).sum();

                let berry_phase = (u_01_10 * u_10_11 * u_11_01 * u_01_00).arg();
                chern += berry_phase;
            }
        }

        chern / (2.0 * PI)
    }

    /// Get ground state of 2x2 Hamiltonian
    fn ground_state(h: &Array2<Complex64>) -> Array1<Complex64> {
        // For 2x2: eigenvalues are (tr ± sqrt(tr² - 4det))/2
        let tr = h[[0, 0]] + h[[1, 1]];
        let det = h[[0, 0]] * h[[1, 1]] - h[[0, 1]] * h[[1, 0]];
        let disc = (tr * tr - Complex64::new(4.0, 0.0) * det).sqrt();
        
        let e_minus = (tr - disc) / Complex64::new(2.0, 0.0);
        
        // Eigenvector for lower eigenvalue
        // (H - E)v = 0
        let a = h[[0, 0]] - e_minus;
        let b = h[[0, 1]];
        
        let mut v = if b.norm() > 1e-10 {
            Array1::from_vec(vec![-b, a])
        } else {
            Array1::from_vec(vec![Complex64::new(1.0, 0.0), Complex64::new(0.0, 0.0)])
        };
        
        let norm: f64 = v.iter().map(|x| x.norm_sqr()).sum::<f64>().sqrt();
        v.mapv_inplace(|x| x / Complex64::new(norm, 0.0));
        
        v
    }
}

/// Haldane model: Chern insulator on honeycomb lattice
pub struct HaldaneModel {
    /// Nearest-neighbor hopping
    pub t1: f64,
    /// Next-nearest-neighbor hopping
    pub t2: f64,
    /// Sublattice potential
    pub m: f64,
    /// Phase for NNN hopping
    pub phi: f64,
}

impl HaldaneModel {
    pub fn new(t1: f64, t2: f64, m: f64, phi: f64) -> Self {
        Self { t1, t2, m, phi }
    }

    /// Bloch Hamiltonian H(k)
    pub fn hamiltonian(&self, kx: f64, ky: f64) -> Array2<Complex64> {
        let a = 1.0;  // Lattice constant
        
        // Nearest-neighbor vectors
        let d1 = [0.0, a / 3.0_f64.sqrt()];
        let d2 = [a / 2.0, -a / (2.0 * 3.0_f64.sqrt())];
        let d3 = [-a / 2.0, -a / (2.0 * 3.0_f64.sqrt())];
        
        // f(k) = sum of e^{ik·d_i}
        let f_k = Complex64::new(0.0, kx * d1[0] + ky * d1[1]).exp()
                + Complex64::new(0.0, kx * d2[0] + ky * d2[1]).exp()
                + Complex64::new(0.0, kx * d3[0] + ky * d3[1]).exp();
        
        // NNN vectors
        let b1 = [a, 0.0];
        let b2 = [-a / 2.0, a * 3.0_f64.sqrt() / 2.0];
        let b3 = [-a / 2.0, -a * 3.0_f64.sqrt() / 2.0];
        
        // g(k) = sum of sin(k·b_i)
        let g_k = (kx * b1[0] + ky * b1[1]).sin()
                + (kx * b2[0] + ky * b2[1]).sin()
                + (kx * b3[0] + ky * b3[1]).sin();
        
        let mut h = Array2::zeros((2, 2));
        
        // Diagonal: m ± 2t2 sin(φ) g(k)
        let diag = 2.0 * self.t2 * self.phi.sin() * g_k;
        h[[0, 0]] = Complex64::new(self.m + diag, 0.0);
        h[[1, 1]] = Complex64::new(-self.m - diag, 0.0);
        
        // Off-diagonal: t1 f(k)
        h[[0, 1]] = -self.t1 * f_k;
        h[[1, 0]] = -self.t1 * f_k.conj();
        
        h
    }

    /// Compute Chern number
    pub fn chern_number(&self, n_k: usize) -> f64 {
        ChernNumber::compute(|kx, ky| self.hamiltonian(kx, ky), n_k)
    }

    /// Check if in topological phase
    pub fn is_topological(&self) -> bool {
        // Topological when |m| < 3√3 t2 |sin(φ)|
        let critical = 3.0 * 3.0_f64.sqrt() * self.t2 * self.phi.sin().abs();
        self.m.abs() < critical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kitaev_chain_topological_phase() {
        // Topological: |μ| < 2t, Δ ≠ 0
        let chain = KitaevChain::new(10, 0.5, 1.0, 0.5);
        assert!(chain.is_topological());

        // Trivial: |μ| > 2t
        let chain_trivial = KitaevChain::new(10, 3.0, 1.0, 0.5);
        assert!(!chain_trivial.is_topological());
    }

    #[test]
    fn test_kitaev_winding_number() {
        // Topological phase: |W| = 1
        let chain = KitaevChain::new(10, 0.5, 1.0, 0.5);
        let w = chain.winding_number();
        assert!(w.abs() == 1, "Winding number in topological phase should be ±1, got {}", w);

        // Trivial phase: W = 0
        let chain_trivial = KitaevChain::new(10, 3.0, 1.0, 0.5);
        let w_trivial = chain_trivial.winding_number();
        assert_eq!(w_trivial, 0, "Winding number in trivial phase should be 0");
    }

    #[test]
    fn test_kitaev_majorana_modes() {
        let chain = KitaevChain::new(10, 0.5, 1.0, 0.5);
        let modes = chain.majorana_modes();
        
        assert!(modes.is_some(), "Should have Majorana modes in topological phase");
        
        let (gamma_l, gamma_r) = modes.unwrap();
        
        // Check normalization
        let norm_l: f64 = gamma_l.iter().map(|x| x.norm_sqr()).sum();
        let norm_r: f64 = gamma_r.iter().map(|x| x.norm_sqr()).sum();
        
        assert!((norm_l - 1.0).abs() < 1e-10);
        assert!((norm_r - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_toric_code_degeneracy() {
        let toric = ToricCode::new(2, 2);
        assert_eq!(toric.ground_state_degeneracy(), 4);
    }

    #[test]
    fn test_toric_code_edges() {
        let toric = ToricCode::new(3, 3);
        
        // Check vertex has 4 edges
        let v_edges = toric.vertex_edges(1, 1);
        assert_eq!(v_edges.len(), 4);
        
        // Check plaquette has 4 edges
        let p_edges = toric.plaquette_edges(1, 1);
        assert_eq!(p_edges.len(), 4);
    }

    #[test]
    fn test_haldane_topological_phase() {
        // Topological: |m| < 3√3 t2 |sin(φ)|
        let haldane = HaldaneModel::new(1.0, 0.3, 0.5, PI / 2.0);
        assert!(haldane.is_topological());

        // Trivial: large m
        let haldane_trivial = HaldaneModel::new(1.0, 0.3, 2.0, PI / 2.0);
        assert!(!haldane_trivial.is_topological());
    }

    #[test]
    fn test_chern_number_trivial() {
        // Trivial insulator: C = 0
        let h_trivial = |kx: f64, ky: f64| {
            let mut h = Array2::zeros((2, 2));
            h[[0, 0]] = Complex64::new(1.0, 0.0);
            h[[1, 1]] = Complex64::new(-1.0, 0.0);
            h
        };
        
        let c = ChernNumber::compute(h_trivial, 20);
        assert!(c.abs() < 0.1, "Trivial insulator should have C ≈ 0, got {}", c);
    }
}
