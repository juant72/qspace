//! Resonance Engine
//!
//! Models oscillatory dynamics and synchronization phenomena.
//! Based on Kuramoto model and extensions.

use crate::relation_graph::RelationGraph;
use num_complex::Complex64;

/// Resonance engine configuration
pub struct ResonanceConfig {
    pub coupling_strength: f64,
    pub noise_level: f64,
    pub sync_threshold: f64,
}

impl Default for ResonanceConfig {
    fn default() -> Self {
        Self {
            coupling_strength: 0.5,
            noise_level: 0.01,
            sync_threshold: 0.8,
        }
    }
}

/// Synchronized cluster
#[derive(Clone, Debug)]
pub struct SyncCluster {
    pub nodes: Vec<crate::NodeId>,
    pub mean_phase: f64,
    pub coherence: f64,
    pub frequency: f64,
}

/// Resonance engine
pub struct ResonanceEngine {
    config: ResonanceConfig,
    clusters: Vec<SyncCluster>,
}

impl ResonanceEngine {
    pub fn new(coupling: f64, noise: f64) -> Self {
        Self {
            config: ResonanceConfig {
                coupling_strength: coupling,
                noise_level: noise,
                ..Default::default()
            },
            clusters: Vec::new(),
        }
    }

    /// Update resonances in the graph
    pub fn update(&mut self, graph: &mut RelationGraph, _dt: f64) {
        // Detect synchronized clusters
        self.clusters = self.find_sync_clusters(graph);
    }

    /// Find synchronized clusters using phase coherence
    pub fn find_sync_clusters(&self, graph: &RelationGraph) -> Vec<SyncCluster> {
        let mut clusters = Vec::new();
        let mut visited = std::collections::HashSet::new();

        for (&node_id, node) in &graph.nodes {
            if visited.contains(&node_id) {
                continue;
            }

            // Start a new potential cluster
            let mut cluster_nodes = vec![node_id];
            let mut cluster_phases = vec![node.state.phase];
            visited.insert(node_id);

            // BFS to find phase-coherent neighbors
            let mut queue = vec![node_id];
            while let Some(current) = queue.pop() {
                if let Some(current_node) = graph.nodes.get(&current) {
                    for &neighbor_id in &current_node.neighbors {
                        if visited.contains(&neighbor_id) {
                            continue;
                        }

                        if let Some(neighbor) = graph.nodes.get(&neighbor_id) {
                            // Check phase coherence
                            let phase_diff = (current_node.state.phase - neighbor.state.phase).abs();
                            let phase_diff = phase_diff.min(std::f64::consts::TAU - phase_diff);

                            if phase_diff < std::f64::consts::PI / 4.0 {
                                cluster_nodes.push(neighbor_id);
                                cluster_phases.push(neighbor.state.phase);
                                visited.insert(neighbor_id);
                                queue.push(neighbor_id);
                            }
                        }
                    }
                }
            }

            // Only keep clusters with multiple nodes
            if cluster_nodes.len() >= 2 {
                let mean_phase = self.circular_mean(&cluster_phases);
                let coherence = self.phase_coherence(&cluster_phases);
                let frequency = cluster_nodes
                    .iter()
                    .filter_map(|id| graph.nodes.get(id))
                    .map(|n| n.state.frequency)
                    .sum::<f64>()
                    / cluster_nodes.len() as f64;

                clusters.push(SyncCluster {
                    nodes: cluster_nodes,
                    mean_phase,
                    coherence,
                    frequency,
                });
            }
        }

        clusters
    }

    /// Calculate circular mean of phases
    fn circular_mean(&self, phases: &[f64]) -> f64 {
        if phases.is_empty() {
            return 0.0;
        }

        let sum_sin: f64 = phases.iter().map(|p| p.sin()).sum();
        let sum_cos: f64 = phases.iter().map(|p| p.cos()).sum();

        sum_sin.atan2(sum_cos)
    }

    /// Calculate phase coherence (Kuramoto order parameter)
    fn phase_coherence(&self, phases: &[f64]) -> f64 {
        if phases.is_empty() {
            return 0.0;
        }

        let n = phases.len() as f64;
        let sum_sin: f64 = phases.iter().map(|p| p.sin()).sum();
        let sum_cos: f64 = phases.iter().map(|p| p.cos()).sum();

        (sum_sin * sum_sin + sum_cos * sum_cos).sqrt() / n
    }

    /// Calculate interference visibility
    pub fn interference_visibility(&self, graph: &RelationGraph) -> f64 {
        if self.clusters.is_empty() {
            return 0.0;
        }

        // Interference visibility based on cluster coherence
        let total_coherence: f64 = self.clusters.iter().map(|c| c.coherence).sum();
        let max_coherence = self.clusters.len() as f64;

        if max_coherence > 0.0 {
            total_coherence / max_coherence
        } else {
            0.0
        }
    }

    /// Get current clusters
    pub fn clusters(&self) -> &[SyncCluster] {
        &self.clusters
    }

    /// Calculate complex order parameter
    pub fn complex_order_parameter(&self, graph: &RelationGraph) -> Complex64 {
        if graph.nodes.is_empty() {
            return Complex64::new(0.0, 0.0);
        }

        let mut sum = Complex64::new(0.0, 0.0);
        for node in graph.nodes.values() {
            sum += Complex64::from_polar(1.0, node.state.phase);
        }

        sum / graph.nodes.len() as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmergenceConfig, GraphTopology};

    #[test]
    fn test_resonance_engine() {
        let config = EmergenceConfig {
            n_nodes: 20,
            topology: GraphTopology::Random { p: 0.3 },
            ..Default::default()
        };
        let mut graph = RelationGraph::new(&config);
        let mut engine = ResonanceEngine::new(0.5, 0.01);

        // Evolve to allow synchronization
        for _ in 0..100 {
            graph.evolve(0.01);
            engine.update(&mut graph, 0.01);
        }

        let visibility = engine.interference_visibility(&graph);
        assert!(visibility >= 0.0 && visibility <= 1.0);
    }

    #[test]
    fn test_complex_order_parameter() {
        let config = EmergenceConfig {
            n_nodes: 10,
            ..Default::default()
        };
        let graph = RelationGraph::new(&config);
        let engine = ResonanceEngine::new(0.5, 0.01);

        let z = engine.complex_order_parameter(&graph);
        assert!(z.norm() >= 0.0 && z.norm() <= 1.0);
    }
}
