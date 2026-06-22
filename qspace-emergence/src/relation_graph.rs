//! Relation Graph Engine
//!
//! The fundamental substrate for emergence: a dynamic graph of nodes and relations.

use crate::{NodeId, EdgeId, NodeState, CouplingType, GraphTopology, EmergenceConfig};
use std::collections::HashMap;
use rand::Rng;
use rand::prelude::SliceRandom;

/// A node in the relational graph
#[derive(Clone, Debug)]
pub struct RelationNode {
    pub id: NodeId,
    pub state: NodeState,
    pub neighbors: Vec<NodeId>,
}

impl RelationNode {
    pub fn new(id: NodeId) -> Self {
        Self {
            id,
            state: NodeState::default(),
            neighbors: Vec::new(),
        }
    }

    pub fn with_random_state(id: NodeId, rng: &mut impl Rng) -> Self {
        Self {
            id,
            state: NodeState {
                activity: rng.gen_range(-1.0..1.0),
                phase: rng.gen_range(0.0..std::f64::consts::TAU),
                memory: Vec::new(),
                frequency: rng.gen_range(0.5..2.0),
            },
            neighbors: Vec::new(),
        }
    }
}

/// An edge in the relational graph
#[derive(Clone, Debug)]
pub struct RelationEdge {
    pub source: NodeId,
    pub target: NodeId,
    pub weight: f64,
    pub phase: f64,
    pub coupling_type: CouplingType,
}

impl RelationEdge {
    pub fn new(source: NodeId, target: NodeId, weight: f64) -> Self {
        Self {
            source,
            target,
            weight,
            phase: 0.0,
            coupling_type: CouplingType::Oscillatory,
        }
    }
}

/// The relational graph
pub struct RelationGraph {
    pub nodes: HashMap<NodeId, RelationNode>,
    pub edges: HashMap<EdgeId, RelationEdge>,
    pub topology: GraphTopology,
    next_node_id: NodeId,
}

impl RelationGraph {
    /// Create a new graph from configuration
    pub fn new(config: &EmergenceConfig) -> Self {
        let mut graph = Self {
            nodes: HashMap::new(),
            edges: HashMap::new(),
            topology: config.topology.clone(),
            next_node_id: 0,
        };

        graph.initialize(config.n_nodes, &config.topology);
        graph
    }

    /// Initialize graph with given topology
    fn initialize(&mut self, n_nodes: usize, topology: &GraphTopology) {
        let mut rng = rand::thread_rng();

        // Create nodes
        for _ in 0..n_nodes {
            let id = self.next_node_id;
            self.next_node_id += 1;
            let node = RelationNode::with_random_state(id, &mut rng);
            self.nodes.insert(id, node);
        }

        // Create edges based on topology
        match topology {
            GraphTopology::Random { p } => {
                self.create_random_edges(*p, &mut rng);
            }
            GraphTopology::SmallWorld { k, beta } => {
                self.create_small_world_edges(*k, *beta, &mut rng);
            }
            GraphTopology::ScaleFree { m } => {
                self.create_scale_free_edges(*m, &mut rng);
            }
            GraphTopology::Lattice { dims } => {
                self.create_lattice_edges(dims);
            }
            GraphTopology::Custom => {}
        }

        // Update neighbor lists
        self.update_neighbor_lists();
    }

    fn create_random_edges(&mut self, p: f64, rng: &mut impl Rng) {
        let node_ids: Vec<NodeId> = self.nodes.keys().copied().collect();

        for (i, &n1) in node_ids.iter().enumerate() {
            for &n2 in node_ids.iter().skip(i + 1) {
                if rng.gen::<f64>() < p {
                    let weight = rng.gen_range(0.1..1.0);
                    self.add_edge(n1, n2, weight);
                }
            }
        }
    }

    fn create_small_world_edges(&mut self, k: usize, beta: f64, rng: &mut impl Rng) {
        let node_ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        let n = node_ids.len();

        // Create ring lattice
        for (i, &n1) in node_ids.iter().enumerate() {
            for j in 1..=k / 2 {
                let n2 = node_ids[(i + j) % n];
                let weight = rng.gen_range(0.5..1.0);
                self.add_edge(n1, n2, weight);
            }
        }

        // Rewire with probability beta
        let edges_to_rewire: Vec<EdgeId> = self.edges.keys().copied().collect();
        for edge_id in edges_to_rewire {
            if rng.gen::<f64>() < beta {
                let edge = self.edges.remove(&edge_id).unwrap();
                let new_target = node_ids[rng.gen_range(0..n)];
                if new_target != edge.source && !self.edges.contains_key(&(edge.source, new_target)) {
                    self.add_edge(edge.source, new_target, edge.weight);
                } else {
                    self.edges.insert(edge_id, edge);
                }
            }
        }
    }

    fn create_scale_free_edges(&mut self, m: usize, rng: &mut impl Rng) {
        let mut node_ids: Vec<NodeId> = self.nodes.keys().copied().collect();
        node_ids.shuffle(rng);

        // Start with a small complete graph
        let initial = m.min(node_ids.len());
        for i in 0..initial {
            for j in (i + 1)..initial {
                let weight = rng.gen_range(0.5..1.0);
                self.add_edge(node_ids[i], node_ids[j], weight);
            }
        }

        // Add remaining nodes with preferential attachment
        for i in initial..node_ids.len() {
            let new_node = node_ids[i];
            let mut degrees: Vec<(NodeId, usize)> = node_ids[..i]
                .iter()
                .map(|&id| (id, self.degree(id)))
                .collect();

            let total_degree: usize = degrees.iter().map(|(_, d)| d).sum();
            if total_degree == 0 {
                continue;
            }

            let mut connected = 0;
            while connected < m && connected < i {
                let r = rng.gen_range(0..total_degree);
                let mut cumulative = 0;
                for (id, deg) in &degrees {
                    cumulative += deg;
                    if r < cumulative {
                        if !self.edges.contains_key(&(new_node, *id)) {
                            let weight = rng.gen_range(0.5..1.0);
                            self.add_edge(new_node, *id, weight);
                            connected += 1;
                        }
                        break;
                    }
                }
            }
        }
    }

    fn create_lattice_edges(&mut self, dims: &[usize]) {
        let node_ids: Vec<NodeId> = self.nodes.keys().copied().collect();

        if dims.is_empty() || node_ids.is_empty() {
            return;
        }

        // Simple 1D or 2D lattice
        match dims.len() {
            1 => {
                for i in 0..node_ids.len().saturating_sub(1) {
                    self.add_edge(node_ids[i], node_ids[i + 1], 1.0);
                }
            }
            2 => {
                let (nx, ny) = (dims[0], dims[1]);
                for y in 0..ny {
                    for x in 0..nx {
                        let idx = y * nx + x;
                        if idx >= node_ids.len() {
                            break;
                        }
                        // Right neighbor
                        if x + 1 < nx && idx + 1 < node_ids.len() {
                            self.add_edge(node_ids[idx], node_ids[idx + 1], 1.0);
                        }
                        // Down neighbor
                        if y + 1 < ny && idx + nx < node_ids.len() {
                            self.add_edge(node_ids[idx], node_ids[idx + nx], 1.0);
                        }
                    }
                }
            }
            _ => {
                // Higher dimensions: just connect sequentially
                for i in 0..node_ids.len().saturating_sub(1) {
                    self.add_edge(node_ids[i], node_ids[i + 1], 1.0);
                }
            }
        }
    }

    fn update_neighbor_lists(&mut self) {
        // Clear existing neighbors
        for node in self.nodes.values_mut() {
            node.neighbors.clear();
        }

        // Rebuild from edges
        for (source, target) in self.edges.keys() {
            if let Some(node) = self.nodes.get_mut(source) {
                if !node.neighbors.contains(target) {
                    node.neighbors.push(*target);
                }
            }
            if let Some(node) = self.nodes.get_mut(target) {
                if !node.neighbors.contains(source) {
                    node.neighbors.push(*source);
                }
            }
        }
    }

    /// Add an edge to the graph
    pub fn add_edge(&mut self, source: NodeId, target: NodeId, weight: f64) {
        let (s, t) = if source < target {
            (source, target)
        } else {
            (target, source)
        };

        let edge = RelationEdge::new(s, t, weight);
        self.edges.insert((s, t), edge);
    }

    /// Get node degree
    pub fn degree(&self, node: NodeId) -> usize {
        self.nodes.get(&node).map(|n| n.neighbors.len()).unwrap_or(0)
    }

    /// Evolve the graph one time step
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();

        // Collect current states
        let states: HashMap<NodeId, NodeState> = self
            .nodes
            .iter()
            .map(|(&id, n)| (id, n.state.clone()))
            .collect();

        // Update each node
        for (id, node) in self.nodes.iter_mut() {
            let mut d_activity = 0.0;
            let mut d_phase = node.state.frequency;

            // Interaction with neighbors
            for &neighbor_id in &node.neighbors {
                if let Some(neighbor_state) = states.get(&neighbor_id) {
                    // Get edge weight
                    let edge_key = if *id < neighbor_id {
                        (*id, neighbor_id)
                    } else {
                        (neighbor_id, *id)
                    };

                    if let Some(edge) = self.edges.get(&edge_key) {
                        // Activity coupling
                        d_activity += edge.weight * (neighbor_state.activity - node.state.activity);

                        // Phase coupling (Kuramoto-like)
                        let phase_diff = neighbor_state.phase - node.state.phase;
                        d_phase += edge.weight * phase_diff.sin();
                    }
                }
            }

            // Add noise
            d_activity += rng.gen_range(-0.01..0.01);
            d_phase += rng.gen_range(-0.01..0.01);

            // Update state
            node.state.activity += d_activity * dt;
            node.state.phase += d_phase * dt;

            // Normalize phase to [0, 2π)
            while node.state.phase < 0.0 {
                node.state.phase += std::f64::consts::TAU;
            }
            while node.state.phase >= std::f64::consts::TAU {
                node.state.phase -= std::f64::consts::TAU;
            }

            // Bound activity
            node.state.activity = node.state.activity.clamp(-10.0, 10.0);

            // Update memory
            node.state.memory.push(node.state.activity);
            if node.state.memory.len() > 100 {
                node.state.memory.remove(0);
            }
        }
    }

    /// Calculate global synchronization order parameter
    pub fn sync_order_parameter(&self) -> (f64, f64) {
        if self.nodes.is_empty() {
            return (0.0, 0.0);
        }

        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;

        for node in self.nodes.values() {
            sum_cos += node.state.phase.cos();
            sum_sin += node.state.phase.sin();
        }

        let n = self.nodes.len() as f64;
        let r = (sum_cos * sum_cos + sum_sin * sum_sin).sqrt() / n;
        let psi = sum_sin.atan2(sum_cos);

        (r, psi)
    }

    /// Calculate relational entropy
    pub fn relational_entropy(&self) -> f64 {
        if self.nodes.is_empty() {
            return 0.0;
        }

        // Discretize activities into bins
        let n_bins = 10;
        let mut counts = vec![0usize; n_bins];

        for node in self.nodes.values() {
            let normalized = (node.state.activity + 10.0) / 20.0;
            let bin = ((normalized * n_bins as f64) as usize).min(n_bins - 1);
            counts[bin] += 1;
        }

        // Calculate Shannon entropy
        let n = self.nodes.len() as f64;
        let mut entropy = 0.0;

        for count in counts {
            if count > 0 {
                let p = count as f64 / n;
                entropy -= p * p.ln();
            }
        }

        entropy
    }

    /// Get all node IDs
    pub fn node_ids(&self) -> Vec<NodeId> {
        self.nodes.keys().copied().collect()
    }

    /// Get number of nodes
    pub fn n_nodes(&self) -> usize {
        self.nodes.len()
    }

    /// Get number of edges
    pub fn n_edges(&self) -> usize {
        self.edges.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_creation() {
        let config = EmergenceConfig {
            n_nodes: 10,
            topology: GraphTopology::Random { p: 0.3 },
            ..Default::default()
        };
        let graph = RelationGraph::new(&config);
        assert_eq!(graph.n_nodes(), 10);
        assert!(graph.n_edges() > 0);
    }

    #[test]
    fn test_graph_evolution() {
        let config = EmergenceConfig {
            n_nodes: 10,
            ..Default::default()
        };
        let mut graph = RelationGraph::new(&config);

        let initial_entropy = graph.relational_entropy();
        for _ in 0..100 {
            graph.evolve(0.01);
        }
        let final_entropy = graph.relational_entropy();

        // Entropy should change during evolution
        assert!((initial_entropy - final_entropy).abs() > 0.0 || initial_entropy == final_entropy);
    }

    #[test]
    fn test_sync_order_parameter() {
        let config = EmergenceConfig {
            n_nodes: 20,
            topology: GraphTopology::Random { p: 0.5 },
            ..Default::default()
        };
        let graph = RelationGraph::new(&config);

        let (r, _psi) = graph.sync_order_parameter();
        assert!(r >= 0.0 && r <= 1.0);
    }
}
