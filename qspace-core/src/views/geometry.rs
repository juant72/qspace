//! Geometry View - Emergent spacetime from entanglement
//!
//! This view interprets entanglement structure as emergent geometry,
//! inspired by ideas from holography and quantum gravity (ER=EPR, etc.)
//!
//! Key insight: Entanglement defines distances. Highly entangled subsystems
//! are "close" in the emergent geometry.

use crate::substrate::{QuantumSubstrate, QuantumState, EntanglementStructure};
use crate::error::{Error, Result};
use super::traits::QuantumView;
use ndarray::{Array1, Array2};
use num_complex::Complex64;

/// Geometry view - sees emergent spacetime from entanglement
pub struct GeometryView {
    substrate: QuantumSubstrate,
    /// Number of "points" (subsystems)
    n_points: usize,
    /// Cached distance matrix
    distances: Option<Array2<f64>>,
    /// Cached embedding coordinates
    embedding: Option<Vec<[f64; 3]>>,
}

/// Geometric properties of the emergent space
#[derive(Clone, Debug)]
pub struct EmergentGeometry {
    /// Distance matrix d(i,j) derived from entanglement
    pub distances: Array2<f64>,
    /// Effective dimension of the emergent space
    pub effective_dimension: f64,
    /// Total "volume" (related to total entanglement)
    pub volume: f64,
    /// Curvature estimate
    pub curvature: f64,
    /// 3D embedding coordinates for visualization
    pub embedding: Vec<[f64; 3]>,
    /// Connectivity graph (edges where distance < threshold)
    pub edges: Vec<(usize, usize, f64)>,
}

impl GeometryView {
    /// Create a new geometry view
    pub fn new(n_points: usize, local_dim: usize) -> Result<Self> {
        use crate::substrate::HilbertSpace;
        
        let dims = vec![local_dim; n_points];
        let hilbert = HilbertSpace::new(&dims);
        let total_dim = hilbert.dimension();
        
        let substrate = QuantumSubstrate::new(hilbert)
            .with_state(QuantumState::vacuum(total_dim));
        
        Ok(Self {
            substrate,
            n_points,
            distances: None,
            embedding: None,
        })
    }
    
    /// Number of points in the emergent geometry
    pub fn n_points(&self) -> usize {
        self.n_points
    }
    
    /// Compute the emergent geometry from current state
    pub fn compute_geometry(&mut self) -> EmergentGeometry {
        let ent = self.substrate.entanglement();
        
        // Compute distance matrix from mutual information
        let distances = self.compute_distances(&ent);
        
        // Compute effective dimension
        let effective_dimension = self.estimate_dimension(&distances);
        
        // Compute volume (total entanglement)
        let volume = ent.total_entanglement;
        
        // Estimate curvature
        let curvature = self.estimate_curvature(&distances);
        
        // Compute 3D embedding for visualization
        let embedding = self.mds_embedding(&distances, 3);
        
        // Build edge list
        let edges = self.build_edges(&distances, 1.0);
        
        // Cache results
        self.distances = Some(distances.clone());
        self.embedding = Some(embedding.clone());
        
        EmergentGeometry {
            distances,
            effective_dimension,
            volume,
            curvature,
            embedding,
            edges,
        }
    }
    
    /// Get distance between two points
    pub fn distance(&self, i: usize, j: usize) -> f64 {
        if let Some(ref d) = self.distances {
            d[[i, j]]
        } else {
            // Compute on the fly
            let ent = self.substrate.entanglement();
            let mi = ent.mutual_info(i, j);
            self.mutual_info_to_distance(mi)
        }
    }
    
    /// Get 3D position of a point (for visualization)
    pub fn position(&self, i: usize) -> [f64; 3] {
        if let Some(ref emb) = self.embedding {
            emb.get(i).copied().unwrap_or([0.0, 0.0, 0.0])
        } else {
            [0.0, 0.0, 0.0]
        }
    }
    
    /// Check if geometry is "connected" (all points reachable)
    pub fn is_connected(&self, threshold: f64) -> bool {
        if let Some(ref d) = self.distances {
            // Simple check: all distances finite and below threshold
            for i in 0..self.n_points {
                for j in 0..self.n_points {
                    if i != j && d[[i, j]] > threshold {
                        return false;
                    }
                }
            }
            true
        } else {
            false
        }
    }
    
    /// Get the "geodesic" (shortest path) between two points
    pub fn geodesic(&self, start: usize, end: usize) -> Vec<usize> {
        // For now, just return direct path
        // Full implementation would use Dijkstra
        vec![start, end]
    }
    
    // === Internal methods ===
    
    fn compute_distances(&self, ent: &EntanglementStructure) -> Array2<f64> {
        let n = self.n_points;
        let mut distances = Array2::zeros((n, n));
        
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    distances[[i, j]] = 0.0;
                } else {
                    let mi = ent.mutual_info(i, j);
                    distances[[i, j]] = self.mutual_info_to_distance(mi);
                }
            }
        }
        
        distances
    }
    
    fn mutual_info_to_distance(&self, mi: f64) -> f64 {
        // Distance ~ 1 / (1 + MI)
        // High MI → small distance (close)
        // Low MI → large distance (far)
        if mi > 1e-10 {
            1.0 / (1.0 + mi)
        } else {
            10.0 // Maximum distance for unentangled
        }
    }
    
    fn estimate_dimension(&self, distances: &Array2<f64>) -> f64 {
        // Estimate dimension from scaling of "volume" with "radius"
        // In d dimensions: V(r) ~ r^d
        
        let n = self.n_points;
        if n < 3 {
            return 1.0;
        }
        
        // Count points within various radii from point 0
        let mut radii = vec![0.5, 1.0, 2.0, 4.0];
        let mut counts: Vec<f64> = Vec::new();
        
        for &r in &radii {
            let count = (0..n)
                .filter(|&j| distances[[0, j]] < r)
                .count() as f64;
            counts.push(count.max(1.0));
        }
        
        // Fit log(count) vs log(radius) to get dimension
        if counts.len() >= 2 && counts[1] > counts[0] {
            let log_ratio = (counts[1] / counts[0]).ln();
            let r_ratio = (radii[1] / radii[0]).ln();
            (log_ratio / r_ratio).max(1.0).min(10.0)
        } else {
            1.0
        }
    }
    
    fn estimate_curvature(&self, distances: &Array2<f64>) -> f64 {
        // Estimate curvature from triangle inequality violations
        // In flat space: d(i,k) ≤ d(i,j) + d(j,k)
        // Positive curvature: triangles are "fatter"
        // Negative curvature: triangles are "thinner"
        
        let n = self.n_points;
        if n < 3 {
            return 0.0;
        }
        
        let mut curvature_sum = 0.0;
        let mut count = 0;
        
        for i in 0..n {
            for j in (i + 1)..n {
                for k in (j + 1)..n {
                    let d_ij = distances[[i, j]];
                    let d_jk = distances[[j, k]];
                    let d_ik = distances[[i, k]];
                    
                    // Deviation from triangle inequality
                    let excess = d_ik - (d_ij + d_jk);
                    curvature_sum += excess;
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
    
    fn mds_embedding(&self, distances: &Array2<f64>, dim: usize) -> Vec<[f64; 3]> {
        // Classical Multidimensional Scaling (MDS)
        // Embed points in `dim` dimensions preserving distances
        
        let n = self.n_points;
        let mut embedding = vec![[0.0, 0.0, 0.0]; n];
        
        if n == 0 {
            return embedding;
        }
        
        if n == 1 {
            return embedding;
        }
        
        // Simple spring-based embedding
        // Initialize randomly
        for i in 0..n {
            embedding[i] = [
                (i as f64) * 0.5,
                ((i * 7) % 5) as f64 * 0.3,
                ((i * 13) % 3) as f64 * 0.2,
            ];
        }
        
        // Iterate to minimize stress
        let learning_rate = 0.1;
        let iterations = 100;
        
        for _ in 0..iterations {
            for i in 0..n {
                let mut force = [0.0, 0.0, 0.0];
                
                for j in 0..n {
                    if i == j {
                        continue;
                    }
                    
                    let target_dist = distances[[i, j]];
                    let dx = embedding[j][0] - embedding[i][0];
                    let dy = embedding[j][1] - embedding[i][1];
                    let dz = embedding[j][2] - embedding[i][2];
                    
                    let current_dist = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
                    let diff = (current_dist - target_dist) / current_dist;
                    
                    force[0] += diff * dx;
                    force[1] += diff * dy;
                    force[2] += diff * dz;
                }
                
                embedding[i][0] += learning_rate * force[0];
                embedding[i][1] += learning_rate * force[1];
                embedding[i][2] += learning_rate * force[2];
            }
        }
        
        embedding
    }
    
    fn build_edges(&self, distances: &Array2<f64>, threshold: f64) -> Vec<(usize, usize, f64)> {
        let n = self.n_points;
        let mut edges = Vec::new();
        
        for i in 0..n {
            for j in (i + 1)..n {
                let d = distances[[i, j]];
                if d < threshold {
                    edges.push((i, j, d));
                }
            }
        }
        
        edges
    }
}

impl QuantumView for GeometryView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        let n_points = substrate.num_subsystems();
        
        Ok(Self {
            substrate,
            n_points,
            distances: None,
            embedding: None,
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
        "Emergent Geometry"
    }
    
    fn is_compatible(_substrate: &QuantumSubstrate) -> bool {
        true // Geometry view is always compatible
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_geometry() {
        let view = GeometryView::new(4, 2).unwrap();
        assert_eq!(view.n_points(), 4);
    }
    
    #[test]
    fn test_product_state_geometry() {
        let mut view = GeometryView::new(3, 2).unwrap();
        let geom = view.compute_geometry();
        
        // Product state: no entanglement → large distances
        for i in 0..3 {
            for j in 0..3 {
                if i != j {
                    assert!(geom.distances[[i, j]] > 0.5, 
                            "Product state should have large distances");
                }
            }
        }
    }
    
    #[test]
    fn test_embedding_dimension() {
        let mut view = GeometryView::new(4, 2).unwrap();
        let geom = view.compute_geometry();
        
        // Should have 4 embedding points
        assert_eq!(geom.embedding.len(), 4);
    }
    
    #[test]
    fn test_effective_dimension() {
        let mut view = GeometryView::new(5, 2).unwrap();
        let geom = view.compute_geometry();
        
        // Dimension should be positive
        assert!(geom.effective_dimension >= 1.0);
    }
}
