//! Observer Emergence Engine
//!
//! Detects and models emergent observer-like structures.
//! Studies how measurement and decoherence might emerge from relational dynamics.

use crate::relation_graph::RelationGraph;
use crate::patterns::{PatternEngine, EmergentPattern};
use crate::NodeId;

/// An emergent proto-observer
#[derive(Clone, Debug)]
pub struct EmergentObserver {
    pub id: u64,
    pub core_pattern: EmergentPattern,
    pub memory_capacity: f64,
    pub discrimination_ability: f64,
    pub self_reference: f64,
    pub influence_radius: f64,
}

/// Result of a proto-measurement
#[derive(Clone, Debug)]
pub struct ProtoMeasurement {
    pub observer_id: u64,
    pub target_pattern_id: u64,
    pub outcome: f64,
    pub disturbance: f64,
    pub information_gained: f64,
}

/// Observer emergence engine
pub struct ObserverEngine {
    observers: Vec<EmergentObserver>,
    next_observer_id: u64,
    emergence_score: f64,
}

impl ObserverEngine {
    pub fn new() -> Self {
        Self {
            observers: Vec::new(),
            next_observer_id: 0,
            emergence_score: 0.0,
        }
    }

    /// Detect observer-like structures
    pub fn detect(&mut self, graph: &RelationGraph, patterns: &PatternEngine) {
        self.observers.clear();

        let stable = patterns.stable_patterns();

        for pattern in stable {
            if self.is_observer_like(graph, pattern) {
                let observer = self.create_observer(graph, pattern);
                self.observers.push(observer);
            }
        }

        // Update emergence score
        self.emergence_score = if self.observers.is_empty() {
            0.0
        } else {
            self.observers.iter().map(|o| o.self_reference).sum::<f64>()
                / self.observers.len() as f64
        };
    }

    /// Check if a pattern has observer-like properties
    fn is_observer_like(&self, graph: &RelationGraph, pattern: &EmergentPattern) -> bool {
        // Observer criteria:
        // 1. High stability (persistent)
        // 2. Memory (nodes have history)
        // 3. Self-reference (internal connections)
        // 4. Discrimination (can distinguish states)

        if pattern.stability < 0.6 {
            return false;
        }

        // Check for memory
        let has_memory = pattern.nodes.iter().any(|&id| {
            graph.nodes.get(&id).map(|n| n.state.memory.len() > 10).unwrap_or(false)
        });

        if !has_memory {
            return false;
        }

        // Check for self-reference (internal connectivity)
        let internal_edges = self.count_internal_edges(graph, &pattern.nodes);
        let max_edges = pattern.nodes.len() * (pattern.nodes.len() - 1) / 2;
        let self_reference = if max_edges > 0 {
            internal_edges as f64 / max_edges as f64
        } else {
            0.0
        };

        self_reference > 0.3
    }

    /// Count edges within a set of nodes
    fn count_internal_edges(&self, graph: &RelationGraph, nodes: &[NodeId]) -> usize {
        let mut count = 0;
        for (i, &n1) in nodes.iter().enumerate() {
            for &n2 in nodes.iter().skip(i + 1) {
                let key = if n1 < n2 { (n1, n2) } else { (n2, n1) };
                if graph.edges.contains_key(&key) {
                    count += 1;
                }
            }
        }
        count
    }

    /// Create an observer from a pattern
    fn create_observer(&mut self, graph: &RelationGraph, pattern: &EmergentPattern) -> EmergentObserver {
        let id = self.next_observer_id;
        self.next_observer_id += 1;

        // Memory capacity: average memory length of nodes
        let memory_capacity = pattern.nodes.iter()
            .filter_map(|&id| graph.nodes.get(&id))
            .map(|n| n.state.memory.len() as f64)
            .sum::<f64>() / pattern.nodes.len().max(1) as f64;

        // Discrimination ability: variance in node activities
        let activities: Vec<f64> = pattern.nodes.iter()
            .filter_map(|&id| graph.nodes.get(&id))
            .map(|n| n.state.activity)
            .collect();

        let discrimination_ability = if activities.len() > 1 {
            let mean = activities.iter().sum::<f64>() / activities.len() as f64;
            let variance = activities.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
                / activities.len() as f64;
            variance.sqrt().min(1.0)
        } else {
            0.0
        };

        // Self-reference
        let internal_edges = self.count_internal_edges(graph, &pattern.nodes);
        let max_edges = pattern.nodes.len() * (pattern.nodes.len() - 1) / 2;
        let self_reference = if max_edges > 0 {
            internal_edges as f64 / max_edges as f64
        } else {
            0.0
        };

        // Influence radius: average degree of nodes
        let influence_radius = pattern.nodes.iter()
            .filter_map(|&id| graph.nodes.get(&id))
            .map(|n| n.neighbors.len() as f64)
            .sum::<f64>() / pattern.nodes.len().max(1) as f64;

        EmergentObserver {
            id,
            core_pattern: pattern.clone(),
            memory_capacity,
            discrimination_ability,
            self_reference,
            influence_radius,
        }
    }

    /// Simulate a proto-measurement
    pub fn proto_measurement(
        &self,
        observer: &EmergentObserver,
        target: &EmergentPattern,
        graph: &RelationGraph,
    ) -> ProtoMeasurement {
        // Outcome: based on correlation between observer and target
        let correlation = observer.core_pattern.similarity(target);

        // Disturbance: how much the measurement affects the target
        // Higher observer influence → more disturbance
        let disturbance = observer.influence_radius / 10.0 * (1.0 - target.stability);

        // Information gained: based on discrimination ability
        let information_gained = observer.discrimination_ability * target.information_content;

        ProtoMeasurement {
            observer_id: observer.id,
            target_pattern_id: target.id,
            outcome: correlation,
            disturbance,
            information_gained,
        }
    }

    /// Calculate decoherence induced by an observer
    pub fn induced_decoherence(
        &self,
        observer: &EmergentObserver,
        graph: &RelationGraph,
    ) -> f64 {
        // Decoherence is proportional to:
        // 1. Observer's influence radius
        // 2. Number of connections to external nodes

        let observer_nodes: std::collections::HashSet<_> =
            observer.core_pattern.nodes.iter().copied().collect();

        let external_connections: usize = observer.core_pattern.nodes.iter()
            .filter_map(|&id| graph.nodes.get(&id))
            .map(|n| n.neighbors.iter().filter(|&&neighbor| !observer_nodes.contains(&neighbor)).count())
            .sum();

        let max_external = observer.core_pattern.nodes.len() * graph.n_nodes();

        if max_external > 0 {
            external_connections as f64 / max_external as f64
        } else {
            0.0
        }
    }

    /// Get emergence score
    pub fn emergence_score(&self) -> f64 {
        self.emergence_score
    }

    /// Get all detected observers
    pub fn observers(&self) -> &[EmergentObserver] {
        &self.observers
    }

    /// Check if any observer has emerged
    pub fn has_observers(&self) -> bool {
        !self.observers.is_empty()
    }
}

impl Default for ObserverEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmergenceConfig, GraphTopology};

    #[test]
    fn test_observer_engine() {
        let config = EmergenceConfig {
            n_nodes: 50,
            topology: GraphTopology::SmallWorld { k: 4, beta: 0.3 },
            ..Default::default()
        };
        let mut graph = RelationGraph::new(&config);
        let mut patterns = PatternEngine::new(100, 0.7);
        let mut observer_engine = ObserverEngine::new();

        // Evolve to generate patterns
        for _ in 0..500 {
            graph.evolve(0.01);
            patterns.detect(&graph);
        }

        observer_engine.detect(&graph, &patterns);

        let score = observer_engine.emergence_score();
        assert!(score >= 0.0 && score <= 1.0);
    }
}
