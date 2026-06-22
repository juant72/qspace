//! QSpace Emergence Layer
//!
//! Pre-quantum foundational layer exploring whether quantum mechanics
//! can emerge from relational structures.
//!
//! # Core Philosophy
//!
//! **The relation is more fundamental than the object.**
//!
//! A node alone contains no information. You need at least a relation.
//! "Nodes" are merely intersection points where relations meet.
//!
//! # The Complete Emergence Chain
//!
//! ```text
//! Relación (con Historia)  ← The "conceptual atom"
//!     ↓
//! Resonancia
//!     ↓
//! Persistencia
//!     ↓
//! Diferenciación
//!     ↓
//! Información
//!     ↓
//! Correlación
//!     ↓
//! Coherencia
//!     ↓
//! ¿Fenómeno Cuántico?
//! ```
//!
//! # Key Insight
//!
//! The "conceptual atom" is not just a relation, but a
//! **relation that preserves memory of previous interactions**.
//!
//! Without history → no persistence
//! Without persistence → no differentiation
//! Without differentiation → no information
//! Without information → nothing can evolve toward complex structure

pub mod relation_graph;
pub mod relational_substrate;
pub mod emergence_chain;
pub mod phase_diagram;
pub mod falsification;
pub mod prediction;
pub mod possibility;
pub mod emergent_constraint;
pub mod symmetry_breaking;
pub mod resonance;
pub mod patterns;
pub mod geometry;
pub mod information;
pub mod observer;
pub mod bridge;

pub use relation_graph::*;
pub use relational_substrate::*;
pub use emergence_chain::*;
pub use phase_diagram::*;
pub use falsification::*;
pub use prediction::*;
pub use possibility::*;
pub use resonance::*;
pub use patterns::*;
pub use geometry::*;
pub use information::*;
pub use observer::*;
pub use bridge::*;

#[allow(unused_imports)]
use num_complex::Complex64;
#[allow(unused_imports)]
use std::collections::HashMap;

/// Unique identifier for nodes
pub type NodeId = u64;

/// Unique identifier for edges
pub type EdgeId = (NodeId, NodeId);

/// Unique identifier for patterns
pub type PatternId = u64;

/// Node state (pre-quantum)
#[derive(Clone, Debug)]
pub struct NodeState {
    /// Internal activity level
    pub activity: f64,
    /// Phase (for oscillatory dynamics)
    pub phase: f64,
    /// Memory of past states
    pub memory: Vec<f64>,
    /// Natural frequency
    pub frequency: f64,
}

impl Default for NodeState {
    fn default() -> Self {
        Self {
            activity: 0.0,
            phase: 0.0,
            memory: Vec::new(),
            frequency: 1.0,
        }
    }
}

/// Coupling type between nodes
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CouplingType {
    /// Excitatory coupling (positive)
    Excitatory,
    /// Inhibitory coupling (negative)
    Inhibitory,
    /// Oscillatory coupling (phase-dependent)
    Oscillatory,
    /// Information coupling (correlation-based)
    Informational,
}

/// Graph topology type
#[derive(Clone, Debug)]
pub enum GraphTopology {
    /// Random Erdős–Rényi graph
    Random { p: f64 },
    /// Small-world (Watts-Strogatz)
    SmallWorld { k: usize, beta: f64 },
    /// Scale-free (Barabási-Albert)
    ScaleFree { m: usize },
    /// Regular lattice
    Lattice { dims: Vec<usize> },
    /// Custom topology
    Custom,
}

/// Emergence metrics
#[derive(Clone, Debug, Default)]
pub struct EmergenceMetrics {
    /// Superposition index (0 = classical, 1 = full superposition)
    pub superposition_index: f64,
    /// Interference visibility
    pub interference_visibility: f64,
    /// Proto-entanglement measure
    pub entanglement_measure: f64,
    /// Born rule fidelity
    pub born_rule_fidelity: f64,
    /// Effective dimension
    pub effective_dimension: f64,
    /// Information content (bits)
    pub information_bits: f64,
    /// Observer emergence score
    pub observer_score: f64,
}

/// Configuration for emergence simulation
#[derive(Clone, Debug)]
pub struct EmergenceConfig {
    /// Number of nodes
    pub n_nodes: usize,
    /// Graph topology
    pub topology: GraphTopology,
    /// Time step
    pub dt: f64,
    /// Coupling strength
    pub coupling: f64,
    /// Noise level
    pub noise: f64,
    /// Memory depth for patterns
    pub memory_depth: usize,
    /// Pattern detection threshold
    pub pattern_threshold: f64,
}

impl Default for EmergenceConfig {
    fn default() -> Self {
        Self {
            n_nodes: 100,
            topology: GraphTopology::Random { p: 0.1 },
            dt: 0.01,
            coupling: 0.5,
            noise: 0.01,
            memory_depth: 100,
            pattern_threshold: 0.8,
        }
    }
}

/// Main emergence simulation
pub struct EmergenceSimulation {
    pub graph: relation_graph::RelationGraph,
    pub resonance: resonance::ResonanceEngine,
    pub patterns: patterns::PatternEngine,
    pub geometry: geometry::GeometryEngine,
    pub information: information::InformationEngine,
    pub observer: observer::ObserverEngine,
    pub config: EmergenceConfig,
    pub time: f64,
    pub metrics_history: Vec<EmergenceMetrics>,
}

impl EmergenceSimulation {
    /// Create new emergence simulation
    pub fn new(config: EmergenceConfig) -> Self {
        let graph = relation_graph::RelationGraph::new(&config);
        let resonance = resonance::ResonanceEngine::new(config.coupling, config.noise);
        let patterns = patterns::PatternEngine::new(config.memory_depth, config.pattern_threshold);
        let geometry = geometry::GeometryEngine::new();
        let information = information::InformationEngine::new();
        let observer = observer::ObserverEngine::new();

        Self {
            graph,
            resonance,
            patterns,
            geometry,
            information,
            observer,
            config,
            time: 0.0,
            metrics_history: Vec::new(),
        }
    }

    /// Evolve the system one time step
    pub fn step(&mut self) {
        // 1. Evolve graph dynamics
        self.graph.evolve(self.config.dt);

        // 2. Update resonances
        self.resonance.update(&mut self.graph, self.config.dt);

        // 3. Detect patterns
        self.patterns.detect(&self.graph);

        // 4. Update geometry
        self.geometry.update(&self.graph, &self.patterns);

        // 5. Update information
        self.information.update(&self.patterns);

        // 6. Check for observers
        self.observer.detect(&self.graph, &self.patterns);

        self.time += self.config.dt;
    }

    /// Run simulation for n steps
    pub fn run(&mut self, n_steps: usize) {
        for _ in 0..n_steps {
            self.step();
        }
    }

    /// Run until emergence metrics stabilize
    pub fn run_until_stable(&mut self, max_steps: usize, tolerance: f64) -> bool {
        let mut prev_metrics = self.compute_metrics();

        for _ in 0..max_steps {
            self.step();
            let metrics = self.compute_metrics();

            let diff = (metrics.superposition_index - prev_metrics.superposition_index).abs()
                + (metrics.entanglement_measure - prev_metrics.entanglement_measure).abs()
                + (metrics.effective_dimension - prev_metrics.effective_dimension).abs();

            if diff < tolerance {
                return true;
            }

            prev_metrics = metrics;
        }

        false
    }

    /// Compute current emergence metrics
    pub fn compute_metrics(&self) -> EmergenceMetrics {
        EmergenceMetrics {
            superposition_index: self.information.superposition_index(),
            interference_visibility: self.resonance.interference_visibility(&self.graph),
            entanglement_measure: self.information.entanglement_measure(),
            born_rule_fidelity: self.information.born_rule_fidelity(),
            effective_dimension: self.geometry.effective_dimension(),
            information_bits: self.information.total_bits(),
            observer_score: self.observer.emergence_score(),
        }
    }

    /// Record metrics snapshot
    pub fn record_metrics(&mut self) {
        let metrics = self.compute_metrics();
        self.metrics_history.push(metrics);
    }

    /// Check if quantum behavior has emerged
    pub fn quantum_emerged(&self) -> bool {
        let m = self.compute_metrics();
        m.superposition_index > 0.8
            && m.interference_visibility > 0.7
            && m.born_rule_fidelity > 0.9
    }

    /// Get stable patterns (candidate qubits)
    pub fn get_qubit_candidates(&self) -> Vec<&patterns::EmergentPattern> {
        self.patterns
            .stable_patterns()
            .into_iter()
            .filter(|p| {
                p.stability > 0.8 && self.information.is_qubit_like(p)
            })
            .collect()
    }

    /// Get entangled pattern pairs
    pub fn get_entangled_pairs(&self) -> Vec<(&patterns::EmergentPattern, &patterns::EmergentPattern, f64)> {
        let stable = self.patterns.stable_patterns();
        let mut pairs = Vec::new();

        for (i, p1) in stable.iter().enumerate() {
            for p2 in stable.iter().skip(i + 1) {
                let ent = self.information.proto_entanglement(p1, p2);
                if ent > 0.5 {
                    pairs.push((*p1, *p2, ent));
                }
            }
        }

        pairs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_emergence_simulation_creation() {
        let config = EmergenceConfig::default();
        let sim = EmergenceSimulation::new(config);
        assert_eq!(sim.time, 0.0);
    }

    #[test]
    fn test_emergence_step() {
        let config = EmergenceConfig {
            n_nodes: 20,
            ..Default::default()
        };
        let mut sim = EmergenceSimulation::new(config);
        sim.step();
        assert!(sim.time > 0.0);
    }

    #[test]
    fn test_metrics_computation() {
        let config = EmergenceConfig {
            n_nodes: 20,
            ..Default::default()
        };
        let sim = EmergenceSimulation::new(config);
        let metrics = sim.compute_metrics();
        assert!(metrics.effective_dimension >= 0.0);
    }
}
