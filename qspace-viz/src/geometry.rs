//! Emergent geometry from entanglement
//!
//! Implements the concept that entanglement defines an effective geometry.
//! Based on ideas from AdS/CFT and tensor network holography.
//!
//! Key concepts:
//! - Mutual information defines "distance" between subsystems
//! - Entanglement entropy relates to area (Ryu-Takayanagi)
//! - MERA tensor networks generate hyperbolic geometry

use ndarray::Array2;
use num_complex::Complex64;
use serde::Serialize;
use std::collections::HashMap;

/// Emergent geometry calculated from entanglement structure
#[derive(Debug, Clone, Serialize)]
pub struct EmergentGeometry {
    /// Node positions in the emergent space
    pub nodes: Vec<GeometryNode>,
    /// Edges with entanglement-derived distances
    pub edges: Vec<GeometryEdge>,
    /// Effective dimension of the emergent space
    pub effective_dimension: f64,
    /// Total "volume" (related to total entropy)
    pub total_volume: f64,
    /// Curvature estimate (negative = hyperbolic, positive = spherical)
    pub curvature_estimate: f64,
}

/// A node in the emergent geometry
#[derive(Debug, Clone, Serialize)]
pub struct GeometryNode {
    /// Node identifier (mode name)
    pub id: String,
    /// Position in emergent space (2D or 3D embedding)
    pub position: Vec<f64>,
    /// Local entropy (related to "area" in holographic sense)
    pub entropy: f64,
    /// Effective "mass" or importance
    pub weight: f64,
}

/// An edge in the emergent geometry
#[derive(Debug, Clone, Serialize)]
pub struct GeometryEdge {
    /// Source node
    pub from: String,
    /// Target node
    pub to: String,
    /// Entanglement-derived distance
    pub distance: f64,
    /// Mutual information (inverse of distance)
    pub mutual_information: f64,
    /// Negativity (quantum correlation strength)
    pub negativity: f64,
}

/// Calculator for emergent geometry
pub struct GeometryCalculator {
    /// Mode dimensions
    mode_dims: Vec<usize>,
    /// Mode names
    mode_names: Vec<String>,
}

impl GeometryCalculator {
    /// Create a new geometry calculator
    pub fn new(mode_dims: Vec<usize>, mode_names: Vec<String>) -> Self {
        Self { mode_dims, mode_names }
    }
    
    /// Calculate emergent geometry from density matrix
    pub fn calculate(&self, rho: &Array2<Complex64>) -> EmergentGeometry {
        let n_modes = self.mode_dims.len();
        
        // Calculate entanglement metrics
        let entropies = self.calculate_entropies(rho);
        let mutual_info_matrix = self.calculate_mutual_information(rho, &entropies);
        let negativity_matrix = self.calculate_negativity_matrix(rho);
        
        // Convert mutual information to distances
        // d(A,B) = 1 / (1 + I(A:B)) - higher MI means closer
        let distance_matrix: Vec<Vec<f64>> = mutual_info_matrix.iter()
            .map(|row| row.iter().map(|&mi| 1.0 / (1.0 + mi)).collect())
            .collect();
        
        // Embed in 2D using MDS (Multidimensional Scaling)
        let positions = self.mds_embedding(&distance_matrix, 2);
        
        // Build nodes
        let nodes: Vec<GeometryNode> = self.mode_names.iter()
            .enumerate()
            .map(|(i, name)| GeometryNode {
                id: name.clone(),
                position: positions[i].clone(),
                entropy: entropies[i],
                weight: 1.0 / (1.0 + entropies[i]), // Lower entropy = more "classical"
            })
            .collect();
        
        // Build edges
        let mut edges = Vec::new();
        for i in 0..n_modes {
            for j in (i + 1)..n_modes {
                edges.push(GeometryEdge {
                    from: self.mode_names[i].clone(),
                    to: self.mode_names[j].clone(),
                    distance: distance_matrix[i][j],
                    mutual_information: mutual_info_matrix[i][j],
                    negativity: negativity_matrix[i][j],
                });
            }
        }
        
        // Estimate effective dimension from scaling of entropy
        let effective_dimension = self.estimate_dimension(&entropies, &distance_matrix);
        
        // Total volume ~ total entropy
        let total_volume: f64 = entropies.iter().sum();
        
        // Estimate curvature from distance matrix
        let curvature_estimate = self.estimate_curvature(&distance_matrix);
        
        EmergentGeometry {
            nodes,
            edges,
            effective_dimension,
            total_volume,
            curvature_estimate,
        }
    }
    
    /// Calculate Von Neumann entropy for each mode
    fn calculate_entropies(&self, rho: &Array2<Complex64>) -> Vec<f64> {
        let n_modes = self.mode_dims.len();
        let mut entropies = Vec::with_capacity(n_modes);
        
        for mode_idx in 0..n_modes {
            let rho_reduced = self.partial_trace_except(rho, mode_idx);
            let entropy = von_neumann_entropy(&rho_reduced);
            entropies.push(entropy);
        }
        
        entropies
    }
    
    /// Calculate pairwise mutual information
    fn calculate_mutual_information(&self, rho: &Array2<Complex64>, entropies: &[f64]) -> Vec<Vec<f64>> {
        let n_modes = self.mode_dims.len();
        let mut mi_matrix = vec![vec![0.0; n_modes]; n_modes];
        
        for i in 0..n_modes {
            for j in (i + 1)..n_modes {
                let rho_ij = self.partial_trace_to_pair(rho, i, j);
                let s_ab = von_neumann_entropy(&rho_ij);
                let mi = (entropies[i] + entropies[j] - s_ab).max(0.0);
                mi_matrix[i][j] = mi;
                mi_matrix[j][i] = mi;
            }
        }
        
        mi_matrix
    }
    
    /// Calculate pairwise negativity
    fn calculate_negativity_matrix(&self, rho: &Array2<Complex64>) -> Vec<Vec<f64>> {
        let n_modes = self.mode_dims.len();
        let mut neg_matrix = vec![vec![0.0; n_modes]; n_modes];
        
        for i in 0..n_modes {
            for j in (i + 1)..n_modes {
                let rho_ij = self.partial_trace_to_pair(rho, i, j);
                let neg = logarithmic_negativity(&rho_ij, self.mode_dims[i], self.mode_dims[j]);
                neg_matrix[i][j] = neg;
                neg_matrix[j][i] = neg;
            }
        }
        
        neg_matrix
    }
    
    /// Multidimensional scaling to embed distance matrix in low-D space
    fn mds_embedding(&self, distances: &[Vec<f64>], target_dim: usize) -> Vec<Vec<f64>> {
        let n = distances.len();
        
        if n == 0 {
            return vec![];
        }
        if n == 1 {
            return vec![vec![0.0; target_dim]];
        }
        
        // Simple MDS: use spring-based relaxation
        // Initialize positions randomly
        let mut positions: Vec<Vec<f64>> = (0..n)
            .map(|i| {
                let angle = 2.0 * std::f64::consts::PI * i as f64 / n as f64;
                vec![angle.cos(), angle.sin()]
            })
            .collect();
        
        // Relaxation iterations
        for _ in 0..100 {
            let mut forces: Vec<Vec<f64>> = vec![vec![0.0; target_dim]; n];
            
            for i in 0..n {
                for j in (i + 1)..n {
                    // Current distance
                    let mut current_dist = 0.0;
                    for d in 0..target_dim {
                        current_dist += (positions[i][d] - positions[j][d]).powi(2);
                    }
                    current_dist = current_dist.sqrt().max(0.01);
                    
                    // Target distance
                    let target_dist = distances[i][j];
                    
                    // Force proportional to difference
                    let force_mag = (current_dist - target_dist) * 0.1;
                    
                    for d in 0..target_dim {
                        let direction = (positions[j][d] - positions[i][d]) / current_dist;
                        forces[i][d] += force_mag * direction;
                        forces[j][d] -= force_mag * direction;
                    }
                }
            }
            
            // Apply forces
            for i in 0..n {
                for d in 0..target_dim {
                    positions[i][d] += forces[i][d];
                }
            }
        }
        
        // Center the positions
        let mut center = vec![0.0; target_dim];
        for pos in &positions {
            for d in 0..target_dim {
                center[d] += pos[d];
            }
        }
        for d in 0..target_dim {
            center[d] /= n as f64;
        }
        for pos in &mut positions {
            for d in 0..target_dim {
                pos[d] -= center[d];
            }
        }
        
        positions
    }
    
    /// Estimate effective dimension from entropy scaling
    fn estimate_dimension(&self, entropies: &[f64], _distances: &[Vec<f64>]) -> f64 {
        // In holographic theories, entropy scales as area ~ L^(d-1)
        // For a 1D chain, d_eff ≈ 1 + log(S_max) / log(L)
        
        let n = entropies.len();
        if n < 2 {
            return 1.0;
        }
        
        let max_entropy = entropies.iter().cloned().fold(0.0_f64, f64::max);
        let avg_entropy: f64 = entropies.iter().sum::<f64>() / n as f64;
        
        // Rough estimate: higher entropy spread suggests higher dimension
        if max_entropy > 0.01 {
            1.0 + (avg_entropy / max_entropy).min(2.0)
        } else {
            1.0
        }
    }
    
    /// Estimate curvature from distance matrix
    fn estimate_curvature(&self, distances: &[Vec<f64>]) -> f64 {
        let n = distances.len();
        if n < 3 {
            return 0.0;
        }
        
        // Check triangle inequality violations
        // In hyperbolic space, triangles are "thin" (sum of two sides >> third)
        // In spherical space, triangles are "fat"
        
        let mut curvature_sum = 0.0;
        let mut count = 0;
        
        for i in 0..n {
            for j in (i + 1)..n {
                for k in (j + 1)..n {
                    let d_ij = distances[i][j];
                    let d_jk = distances[j][k];
                    let d_ik = distances[i][k];
                    
                    // Excess = (d_ij + d_jk) - d_ik
                    // Positive excess suggests hyperbolic (negative curvature)
                    let excess = (d_ij + d_jk) - d_ik;
                    let normalized_excess = excess / (d_ij + d_jk + d_ik + 0.01);
                    
                    curvature_sum -= normalized_excess; // Negative for hyperbolic
                    count += 1;
                }
            }
        }
        
        if count > 0 {
            curvature_sum / count as f64
        } else {
            0.0
        }
    }
    
    /// Partial trace keeping only one mode
    fn partial_trace_except(&self, rho: &Array2<Complex64>, keep_mode: usize) -> Array2<Complex64> {
        let keep_dim = self.mode_dims[keep_mode];
        let total_dim = rho.nrows();
        let mut rho_reduced = Array2::zeros((keep_dim, keep_dim));
        
        for flat_i in 0..total_dim {
            for flat_j in 0..total_dim {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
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
                    rho_reduced[[ni, nj]] += rho[[flat_i, flat_j]];
                }
            }
        }
        
        rho_reduced
    }
    
    /// Partial trace keeping two modes
    fn partial_trace_to_pair(&self, rho: &Array2<Complex64>, mode_a: usize, mode_b: usize) -> Array2<Complex64> {
        let dim_a = self.mode_dims[mode_a];
        let dim_b = self.mode_dims[mode_b];
        let pair_dim = dim_a * dim_b;
        let total_dim = rho.nrows();
        
        let mut rho_pair = Array2::zeros((pair_dim, pair_dim));
        
        for flat_i in 0..total_dim {
            for flat_j in 0..total_dim {
                let multi_i = flat_to_multi(flat_i, &self.mode_dims);
                let multi_j = flat_to_multi(flat_j, &self.mode_dims);
                
                let mut same = true;
                for (k, (&mi, &mj)) in multi_i.iter().zip(multi_j.iter()).enumerate() {
                    if k != mode_a && k != mode_b && mi != mj {
                        same = false;
                        break;
                    }
                }
                
                if same {
                    let pair_i = multi_i[mode_a] * dim_b + multi_i[mode_b];
                    let pair_j = multi_j[mode_a] * dim_b + multi_j[mode_b];
                    rho_pair[[pair_i, pair_j]] += rho[[flat_i, flat_j]];
                }
            }
        }
        
        rho_pair
    }
}

/// Von Neumann entropy
fn von_neumann_entropy(rho: &Array2<Complex64>) -> f64 {
    let dim = rho.nrows();
    let mut eigenvalues: Vec<f64> = (0..dim)
        .map(|i| rho[[i, i]].re.max(0.0))
        .collect();
    
    let sum: f64 = eigenvalues.iter().sum();
    if sum > 1e-15 {
        for ev in &mut eigenvalues {
            *ev /= sum;
        }
    }
    
    let mut entropy = 0.0;
    for &p in &eigenvalues {
        if p > 1e-15 {
            entropy -= p * p.ln();
        }
    }
    
    entropy / std::f64::consts::LN_2
}

/// Logarithmic negativity
fn logarithmic_negativity(rho: &Array2<Complex64>, dim_a: usize, dim_b: usize) -> f64 {
    let total_dim = dim_a * dim_b;
    if rho.nrows() != total_dim {
        return 0.0;
    }
    
    // Partial transpose
    let mut rho_pt = Array2::zeros((total_dim, total_dim));
    for i_a in 0..dim_a {
        for j_a in 0..dim_a {
            for i_b in 0..dim_b {
                for j_b in 0..dim_b {
                    let i = i_a * dim_b + i_b;
                    let j = j_a * dim_b + j_b;
                    let i_pt = i_a * dim_b + j_b;
                    let j_pt = j_a * dim_b + i_b;
                    rho_pt[[i_pt, j_pt]] = rho[[i, j]];
                }
            }
        }
    }
    
    // Trace norm approximation
    let eigenvalues: Vec<f64> = (0..total_dim)
        .map(|i| rho_pt[[i, i]].re)
        .collect();
    let trace_norm: f64 = eigenvalues.iter().map(|&x| x.abs()).sum();
    
    let negativity = ((trace_norm - 1.0) / 2.0).max(0.0);
    if negativity > 1e-10 {
        (1.0 + 2.0 * negativity).log2()
    } else {
        0.0
    }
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

impl EmergentGeometry {
    /// Convert to JSON for visualization
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "nodes": self.nodes,
            "edges": self.edges,
            "effective_dimension": self.effective_dimension,
            "total_volume": self.total_volume,
            "curvature_estimate": self.curvature_estimate,
            "is_hyperbolic": self.curvature_estimate < -0.1,
            "is_flat": self.curvature_estimate.abs() < 0.1,
            "is_spherical": self.curvature_estimate > 0.1
        })
    }
    
    /// Get summary
    pub fn summary(&self) -> String {
        let geometry_type = if self.curvature_estimate < -0.1 {
            "Hyperbolic (AdS-like)"
        } else if self.curvature_estimate > 0.1 {
            "Spherical (dS-like)"
        } else {
            "Flat (Minkowski-like)"
        };
        
        format!(
            "Emergent Geometry:\n\
             - Nodes: {}\n\
             - Effective dimension: {:.2}\n\
             - Total volume: {:.4}\n\
             - Curvature: {:.4} ({})",
            self.nodes.len(),
            self.effective_dimension,
            self.total_volume,
            self.curvature_estimate,
            geometry_type
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_product_state_geometry() {
        // Product state should have flat geometry
        let mut rho = Array2::zeros((4, 4));
        rho[[0, 0]] = Complex64::new(1.0, 0.0);
        
        let calc = GeometryCalculator::new(
            vec![2, 2],
            vec!["A".to_string(), "B".to_string()],
        );
        
        let geom = calc.calculate(&rho);
        
        // Product state: no entanglement, large distances
        assert!(geom.edges[0].mutual_information < 0.1);
    }
    
    #[test]
    fn test_bell_state_geometry() {
        // Bell state should have nodes close together
        let mut rho = Array2::zeros((4, 4));
        let half = Complex64::new(0.5, 0.0);
        rho[[0, 0]] = half;
        rho[[0, 3]] = half;
        rho[[3, 0]] = half;
        rho[[3, 3]] = half;
        
        let calc = GeometryCalculator::new(
            vec![2, 2],
            vec!["A".to_string(), "B".to_string()],
        );
        
        let geom = calc.calculate(&rho);
        
        // Bell state: high entanglement, smaller distance than product state
        assert!(geom.edges[0].mutual_information > 0.5);
        // Distance should be less than 1 (product state distance)
        assert!(geom.edges[0].distance < 1.0);
    }
}
