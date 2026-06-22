//! Emergent Geometry Engine
//!
//! Derives geometric structure (distances, dimensions, curvature)
//! from relational patterns.

use crate::relation_graph::RelationGraph;
use crate::patterns::PatternEngine;
use crate::NodeId;
use std::collections::HashMap;

/// Emergent geometry structure
#[derive(Clone, Debug)]
pub struct EmergentGeometry {
    /// Effective dimension (can be fractional)
    pub dimension: f64,
    /// Distance matrix between nodes
    pub distances: Vec<Vec<f64>>,
    /// Local curvature at each node
    pub curvature: Vec<f64>,
    /// Node ID to index mapping
    pub node_index: HashMap<NodeId, usize>,
}

impl Default for EmergentGeometry {
    fn default() -> Self {
        Self {
            dimension: 0.0,
            distances: Vec::new(),
            curvature: Vec::new(),
            node_index: HashMap::new(),
        }
    }
}

/// Causal structure
#[derive(Clone, Debug)]
pub struct CausalGraph {
    /// Causal relations: (cause, effect, strength)
    pub relations: Vec<(NodeId, NodeId, f64)>,
}

/// Geometry engine
pub struct GeometryEngine {
    geometry: EmergentGeometry,
}

impl GeometryEngine {
    pub fn new() -> Self {
        Self {
            geometry: EmergentGeometry::default(),
        }
    }

    /// Update geometry from current graph state
    pub fn update(&mut self, graph: &RelationGraph, _patterns: &PatternEngine) {
        let node_ids: Vec<NodeId> = graph.node_ids();
        let n = node_ids.len();

        if n == 0 {
            return;
        }

        // Build node index
        self.geometry.node_index.clear();
        for (i, &id) in node_ids.iter().enumerate() {
            self.geometry.node_index.insert(id, i);
        }

        // Compute distance matrix using graph distances
        self.geometry.distances = self.compute_distances(graph, &node_ids);

        // Compute effective dimension
        self.geometry.dimension = self.compute_dimension(&self.geometry.distances);

        // Compute local curvature
        self.geometry.curvature = self.compute_curvature(graph, &node_ids);
    }

    /// Compute relational distances (shortest path in graph)
    fn compute_distances(&self, graph: &RelationGraph, node_ids: &[NodeId]) -> Vec<Vec<f64>> {
        let n = node_ids.len();
        let mut dist = vec![vec![f64::INFINITY; n]; n];

        // Initialize with direct edges
        for (i, &id1) in node_ids.iter().enumerate() {
            dist[i][i] = 0.0;

            if let Some(node) = graph.nodes.get(&id1) {
                for &neighbor in &node.neighbors {
                    if let Some(&j) = self.geometry.node_index.get(&neighbor) {
                        // Use inverse of edge weight as distance
                        let edge_key = if id1 < neighbor {
                            (id1, neighbor)
                        } else {
                            (neighbor, id1)
                        };

                        if let Some(edge) = graph.edges.get(&edge_key) {
                            dist[i][j] = 1.0 / edge.weight.max(0.01);
                        } else {
                            dist[i][j] = 1.0;
                        }
                    }
                }
            }
        }

        // Floyd-Warshall
        for k in 0..n {
            for i in 0..n {
                for j in 0..n {
                    if dist[i][k] + dist[k][j] < dist[i][j] {
                        dist[i][j] = dist[i][k] + dist[k][j];
                    }
                }
            }
        }

        dist
    }

    /// Compute effective dimension using correlation dimension
    fn compute_dimension(&self, distances: &[Vec<f64>]) -> f64 {
        let n = distances.len();
        if n < 3 {
            return 0.0;
        }

        // Collect all finite distances
        let mut all_distances: Vec<f64> = Vec::new();
        for i in 0..n {
            for j in (i + 1)..n {
                if distances[i][j].is_finite() {
                    all_distances.push(distances[i][j]);
                }
            }
        }

        if all_distances.is_empty() {
            return 0.0;
        }

        all_distances.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // Estimate dimension using box-counting approximation
        let max_dist = all_distances.last().copied().unwrap_or(1.0);
        let min_dist = all_distances.first().copied().unwrap_or(0.1).max(0.01);

        if max_dist <= min_dist {
            return 1.0;
        }

        // Count pairs within different radii
        let n_radii = 10;
        let mut counts = Vec::new();
        let mut radii = Vec::new();

        for i in 0..n_radii {
            let r = min_dist * ((max_dist / min_dist).powf(i as f64 / (n_radii - 1) as f64));
            let count = all_distances.iter().filter(|&&d| d <= r).count();
            if count > 0 {
                radii.push(r.ln());
                counts.push((count as f64).ln());
            }
        }

        // Linear regression to estimate dimension
        if counts.len() < 2 {
            return 1.0;
        }

        let n_points = counts.len() as f64;
        let sum_x: f64 = radii.iter().sum();
        let sum_y: f64 = counts.iter().sum();
        let sum_xy: f64 = radii.iter().zip(counts.iter()).map(|(x, y)| x * y).sum();
        let sum_xx: f64 = radii.iter().map(|x| x * x).sum();

        let denom = n_points * sum_xx - sum_x * sum_x;
        if denom.abs() < 1e-10 {
            return 1.0;
        }

        let slope = (n_points * sum_xy - sum_x * sum_y) / denom;

        slope.max(0.0).min(10.0) // Clamp to reasonable range
    }

    /// Compute local curvature using Ollivier-Ricci curvature approximation
    fn compute_curvature(&self, graph: &RelationGraph, node_ids: &[NodeId]) -> Vec<f64> {
        let n = node_ids.len();
        let mut curvature = vec![0.0; n];

        for (i, &id) in node_ids.iter().enumerate() {
            if let Some(node) = graph.nodes.get(&id) {
                if node.neighbors.is_empty() {
                    continue;
                }

                // Simplified curvature: based on clustering coefficient
                let neighbors: Vec<NodeId> = node.neighbors.clone();
                let k = neighbors.len();

                if k < 2 {
                    continue;
                }

                // Count edges between neighbors
                let mut neighbor_edges = 0;
                for (j, &n1) in neighbors.iter().enumerate() {
                    for &n2 in neighbors.iter().skip(j + 1) {
                        let edge_key = if n1 < n2 { (n1, n2) } else { (n2, n1) };
                        if graph.edges.contains_key(&edge_key) {
                            neighbor_edges += 1;
                        }
                    }
                }

                let max_edges = k * (k - 1) / 2;
                let clustering = if max_edges > 0 {
                    neighbor_edges as f64 / max_edges as f64
                } else {
                    0.0
                };

                // High clustering → positive curvature (sphere-like)
                // Low clustering → negative curvature (hyperbolic-like)
                curvature[i] = 2.0 * clustering - 1.0;
            }
        }

        curvature
    }

    /// Get effective dimension
    pub fn effective_dimension(&self) -> f64 {
        self.geometry.dimension
    }

    /// Get current geometry
    pub fn geometry(&self) -> &EmergentGeometry {
        &self.geometry
    }

    /// Compute distance between two nodes
    pub fn distance(&self, n1: NodeId, n2: NodeId) -> Option<f64> {
        let i = self.geometry.node_index.get(&n1)?;
        let j = self.geometry.node_index.get(&n2)?;

        let d = self.geometry.distances.get(*i)?.get(*j)?;
        if d.is_finite() {
            Some(*d)
        } else {
            None
        }
    }

    /// Compute average curvature
    pub fn average_curvature(&self) -> f64 {
        if self.geometry.curvature.is_empty() {
            return 0.0;
        }

        self.geometry.curvature.iter().sum::<f64>() / self.geometry.curvature.len() as f64
    }

    /// Check if geometry is approximately Euclidean
    pub fn is_euclidean(&self, tolerance: f64) -> bool {
        let avg_curv = self.average_curvature();
        avg_curv.abs() < tolerance
    }

    /// Derive causal structure from activity correlations
    pub fn causal_structure(&self, graph: &RelationGraph) -> CausalGraph {
        let mut relations = Vec::new();

        for (&id1, node1) in &graph.nodes {
            for &id2 in &node1.neighbors {
                if let Some(node2) = graph.nodes.get(&id2) {
                    // Use memory to detect causal influence
                    if node1.state.memory.len() >= 2 && node2.state.memory.len() >= 2 {
                        let mem1 = &node1.state.memory;
                        let mem2 = &node2.state.memory;

                        // Simple Granger-like causality: does past of 1 predict 2?
                        let n = mem1.len().min(mem2.len()) - 1;
                        if n > 0 {
                            let mut correlation = 0.0;
                            for i in 0..n {
                                correlation += mem1[i] * mem2[i + 1];
                            }
                            correlation /= n as f64;

                            if correlation.abs() > 0.1 {
                                relations.push((id1, id2, correlation));
                            }
                        }
                    }
                }
            }
        }

        CausalGraph { relations }
    }
}

impl Default for GeometryEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmergenceConfig, GraphTopology};

    #[test]
    fn test_geometry_engine() {
        let config = EmergenceConfig {
            n_nodes: 20,
            topology: GraphTopology::Lattice { dims: vec![4, 5] },
            ..Default::default()
        };
        let graph = RelationGraph::new(&config);
        let patterns = PatternEngine::new(100, 0.8);
        let mut engine = GeometryEngine::new();

        engine.update(&graph, &patterns);

        let dim = engine.effective_dimension();
        // Lattice should have dimension close to 2
        assert!(dim > 0.0);
    }

    #[test]
    fn test_curvature() {
        let config = EmergenceConfig {
            n_nodes: 20,
            topology: GraphTopology::Random { p: 0.3 },
            ..Default::default()
        };
        let graph = RelationGraph::new(&config);
        let patterns = PatternEngine::new(100, 0.8);
        let mut engine = GeometryEngine::new();

        engine.update(&graph, &patterns);

        let avg_curv = engine.average_curvature();
        assert!(avg_curv >= -1.0 && avg_curv <= 1.0);
    }
}
