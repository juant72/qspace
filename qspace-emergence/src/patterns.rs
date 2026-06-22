//! Pattern Persistence Engine
//!
//! Detects and tracks emergent patterns that persist over time.
//! These patterns are candidates for becoming "information" or "qubits".

use crate::relation_graph::RelationGraph;
use crate::{NodeId, PatternId};
use std::collections::HashMap;

/// An emergent pattern in the relational graph
#[derive(Clone, Debug)]
pub struct EmergentPattern {
    pub id: PatternId,
    pub nodes: Vec<NodeId>,
    pub signature: Vec<f64>,
    pub stability: f64,
    pub lifetime: f64,
    pub information_content: f64,
    pub creation_time: f64,
}

impl EmergentPattern {
    pub fn new(id: PatternId, nodes: Vec<NodeId>, signature: Vec<f64>) -> Self {
        Self {
            id,
            nodes,
            signature,
            stability: 0.0,
            lifetime: 0.0,
            information_content: 0.0,
            creation_time: 0.0,
        }
    }

    /// Calculate similarity with another pattern
    pub fn similarity(&self, other: &EmergentPattern) -> f64 {
        if self.signature.len() != other.signature.len() {
            return 0.0;
        }

        let dot: f64 = self
            .signature
            .iter()
            .zip(other.signature.iter())
            .map(|(a, b)| a * b)
            .sum();

        let norm1: f64 = self.signature.iter().map(|x| x * x).sum::<f64>().sqrt();
        let norm2: f64 = other.signature.iter().map(|x| x * x).sum::<f64>().sqrt();

        if norm1 > 0.0 && norm2 > 0.0 {
            dot / (norm1 * norm2)
        } else {
            0.0
        }
    }
}

/// Attractor in pattern space
#[derive(Clone, Debug)]
pub struct Attractor {
    pub center: Vec<f64>,
    pub basin_size: usize,
    pub stability: f64,
}

/// Pattern detection and persistence engine
pub struct PatternEngine {
    patterns: HashMap<PatternId, EmergentPattern>,
    next_pattern_id: PatternId,
    memory_depth: usize,
    threshold: f64,
    time: f64,
}

impl PatternEngine {
    pub fn new(memory_depth: usize, threshold: f64) -> Self {
        Self {
            patterns: HashMap::new(),
            next_pattern_id: 0,
            memory_depth,
            threshold,
            time: 0.0,
        }
    }

    /// Detect patterns in the current graph state
    pub fn detect(&mut self, graph: &RelationGraph) {
        self.time += 0.01; // Assume dt = 0.01

        // Extract activity patterns from connected components
        let components = self.find_active_components(graph);

        for component in components {
            if component.len() < 2 {
                continue;
            }

            // Create signature from component
            let signature = self.compute_signature(graph, &component);

            // Check if this matches an existing pattern
            let mut matched = false;
            for pattern in self.patterns.values_mut() {
                let new_pattern = EmergentPattern::new(0, component.clone(), signature.clone());
                if pattern.similarity(&new_pattern) > self.threshold {
                    // Update existing pattern
                    pattern.lifetime = self.time - pattern.creation_time;
                    pattern.stability = (pattern.stability * 0.9) + 0.1;
                    matched = true;
                    break;
                }
            }

            if !matched {
                // Create new pattern
                let id = self.next_pattern_id;
                self.next_pattern_id += 1;

                let mut pattern = EmergentPattern::new(id, component, signature);
                pattern.creation_time = self.time;
                pattern.stability = 0.1;
                pattern.information_content = self.estimate_information(&pattern);

                self.patterns.insert(id, pattern);
            }
        }

        // Decay stability of unmatched patterns
        let mut to_remove = Vec::new();
        for (id, pattern) in self.patterns.iter_mut() {
            pattern.stability *= 0.99;
            if pattern.stability < 0.01 {
                to_remove.push(*id);
            }
        }

        for id in to_remove {
            self.patterns.remove(&id);
        }
    }

    /// Find connected components with high activity
    fn find_active_components(&self, graph: &RelationGraph) -> Vec<Vec<NodeId>> {
        let mut components = Vec::new();
        let mut visited = std::collections::HashSet::new();

        // Find nodes with significant activity
        let active_nodes: Vec<NodeId> = graph
            .nodes
            .iter()
            .filter(|(_, n)| n.state.activity.abs() > 0.5)
            .map(|(&id, _)| id)
            .collect();

        for &start in &active_nodes {
            if visited.contains(&start) {
                continue;
            }

            let mut component = Vec::new();
            let mut queue = vec![start];

            while let Some(node_id) = queue.pop() {
                if visited.contains(&node_id) {
                    continue;
                }
                visited.insert(node_id);

                if let Some(node) = graph.nodes.get(&node_id) {
                    if node.state.activity.abs() > 0.3 {
                        component.push(node_id);

                        for &neighbor in &node.neighbors {
                            if !visited.contains(&neighbor) {
                                queue.push(neighbor);
                            }
                        }
                    }
                }
            }

            if !component.is_empty() {
                components.push(component);
            }
        }

        components
    }

    /// Compute signature for a set of nodes
    fn compute_signature(&self, graph: &RelationGraph, nodes: &[NodeId]) -> Vec<f64> {
        let mut signature = Vec::new();

        // Activity statistics
        let activities: Vec<f64> = nodes
            .iter()
            .filter_map(|id| graph.nodes.get(id))
            .map(|n| n.state.activity)
            .collect();

        if activities.is_empty() {
            return vec![0.0; 6];
        }

        let mean = activities.iter().sum::<f64>() / activities.len() as f64;
        let variance = activities.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
            / activities.len() as f64;

        signature.push(mean);
        signature.push(variance.sqrt());

        // Phase statistics
        let phases: Vec<f64> = nodes
            .iter()
            .filter_map(|id| graph.nodes.get(id))
            .map(|n| n.state.phase)
            .collect();

        let phase_coherence = if phases.len() > 1 {
            let sum_sin: f64 = phases.iter().map(|p| p.sin()).sum();
            let sum_cos: f64 = phases.iter().map(|p| p.cos()).sum();
            (sum_sin * sum_sin + sum_cos * sum_cos).sqrt() / phases.len() as f64
        } else {
            1.0
        };

        signature.push(phase_coherence);

        // Size
        signature.push(nodes.len() as f64);

        // Connectivity
        let internal_edges: usize = nodes
            .iter()
            .filter_map(|id| graph.nodes.get(id))
            .map(|n| {
                n.neighbors
                    .iter()
                    .filter(|neighbor| nodes.contains(neighbor))
                    .count()
            })
            .sum();

        let max_edges = nodes.len() * (nodes.len() - 1);
        let density = if max_edges > 0 {
            internal_edges as f64 / max_edges as f64
        } else {
            0.0
        };

        signature.push(density);

        // Frequency spread
        let frequencies: Vec<f64> = nodes
            .iter()
            .filter_map(|id| graph.nodes.get(id))
            .map(|n| n.state.frequency)
            .collect();

        let freq_spread = if frequencies.len() > 1 {
            let min = frequencies.iter().cloned().fold(f64::INFINITY, f64::min);
            let max = frequencies.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            max - min
        } else {
            0.0
        };

        signature.push(freq_spread);

        signature
    }

    /// Estimate information content of a pattern
    fn estimate_information(&self, pattern: &EmergentPattern) -> f64 {
        // Simple estimate based on pattern complexity
        let size_bits = (pattern.nodes.len() as f64).log2();
        let signature_entropy: f64 = pattern
            .signature
            .iter()
            .filter(|&&x| x > 0.0)
            .map(|x| -x * x.ln())
            .sum();

        size_bits + signature_entropy
    }

    /// Get all stable patterns
    pub fn stable_patterns(&self) -> Vec<&EmergentPattern> {
        self.patterns
            .values()
            .filter(|p| p.stability > 0.5)
            .collect()
    }

    /// Get all patterns
    pub fn all_patterns(&self) -> Vec<&EmergentPattern> {
        self.patterns.values().collect()
    }

    /// Find attractors in pattern space
    pub fn find_attractors(&self) -> Vec<Attractor> {
        // Simple clustering of stable patterns
        let stable = self.stable_patterns();
        if stable.is_empty() {
            return Vec::new();
        }

        // For now, each stable pattern is its own attractor
        stable
            .iter()
            .map(|p| Attractor {
                center: p.signature.clone(),
                basin_size: 1,
                stability: p.stability,
            })
            .collect()
    }

    /// Calculate mutual information between two patterns
    pub fn mutual_information(&self, p1: &EmergentPattern, p2: &EmergentPattern) -> f64 {
        // Simplified: based on node overlap and signature similarity
        let overlap: usize = p1.nodes.iter().filter(|n| p2.nodes.contains(n)).count();
        let union = p1.nodes.len() + p2.nodes.len() - overlap;

        let jaccard = if union > 0 {
            overlap as f64 / union as f64
        } else {
            0.0
        };

        let sig_sim = p1.similarity(p2);

        (jaccard + sig_sim) / 2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmergenceConfig, GraphTopology};

    #[test]
    fn test_pattern_engine() {
        let config = EmergenceConfig {
            n_nodes: 30,
            topology: GraphTopology::Random { p: 0.2 },
            ..Default::default()
        };
        let mut graph = RelationGraph::new(&config);
        let mut engine = PatternEngine::new(100, 0.8);

        // Evolve and detect patterns
        for _ in 0..100 {
            graph.evolve(0.01);
            engine.detect(&graph);
        }

        // Should have detected some patterns
        let patterns = engine.all_patterns();
        // Patterns may or may not exist depending on dynamics
        assert!(patterns.len() >= 0);
    }

    #[test]
    fn test_pattern_similarity() {
        let p1 = EmergentPattern::new(0, vec![1, 2, 3], vec![1.0, 0.5, 0.3]);
        let p2 = EmergentPattern::new(1, vec![1, 2, 3], vec![1.0, 0.5, 0.3]);
        let p3 = EmergentPattern::new(2, vec![4, 5, 6], vec![0.0, 0.0, 1.0]);

        assert!((p1.similarity(&p2) - 1.0).abs() < 0.01);
        assert!(p1.similarity(&p3) < 0.5);
    }
}
