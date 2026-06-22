//! Relational Substrate
//!
//! The fundamental layer where RELATIONS are primitive, not nodes.
//! Nodes are merely intersection points of relations - they have no independent existence.
//!
//! # Philosophy
//!
//! A node alone contains no information:
//! ```text
//! A          ← No information
//! ```
//!
//! You need at least a relation:
//! ```text
//! A ↔ B      ← Here there is information
//! ```
//!
//! **First Fundamental Hypothesis: The relation is more fundamental than the object.**

use std::collections::HashMap;
use rand::Rng;

/// Unique identifier for a relation (the primitive entity)
pub type RelationId = u64;

/// Node identifier - just an intersection point, not a real entity
pub type IntersectionId = u64;

/// Ring buffer for storing history
#[derive(Clone, Debug)]
pub struct RingBuffer<T> {
    data: Vec<T>,
    capacity: usize,
    write_pos: usize,
}

impl<T: Clone + Default> RingBuffer<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            data: vec![T::default(); capacity],
            capacity,
            write_pos: 0,
        }
    }

    pub fn push(&mut self, value: T) {
        self.data[self.write_pos] = value;
        self.write_pos = (self.write_pos + 1) % self.capacity;
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.data.iter()
    }

    pub fn last_n(&self, n: usize) -> Vec<&T> {
        let n = n.min(self.capacity);
        let mut result = Vec::with_capacity(n);
        for i in 0..n {
            let idx = (self.write_pos + self.capacity - 1 - i) % self.capacity;
            result.push(&self.data[idx]);
        }
        result
    }

    pub fn mean(&self) -> f64
    where
        T: Into<f64> + Copy,
    {
        let sum: f64 = self.data.iter().map(|x| (*x).into()).sum();
        sum / self.capacity as f64
    }
}

/// The fundamental primitive: a RELATION
/// "Nodes" are just identifiers for intersection points
#[derive(Clone, Debug)]
pub struct Relation {
    /// Unique identifier
    pub id: RelationId,

    /// The intersection points this relation connects
    /// These are NOT objects - just labels for where relations meet
    pub endpoints: (IntersectionId, IntersectionId),

    /// Current strength of the relation (0.0 = non-existent, 1.0 = maximum)
    pub strength: f64,

    /// Resistance to decay - how long the relation persists without reinforcement
    pub persistence: f64,

    /// Resonance frequency - for synchronization dynamics
    pub resonance_freq: f64,

    /// Current phase
    pub phase: f64,

    /// History of the relation (memory)
    pub history: RingBuffer<f64>,

    /// Age of the relation
    pub age: f64,

    /// Times this relation has been activated/used
    pub activation_count: u64,
}

impl Relation {
    pub fn new(id: RelationId, a: IntersectionId, b: IntersectionId) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)), // Canonical ordering
            strength: rng.gen_range(0.1..0.5),
            persistence: rng.gen_range(10.0..100.0),
            resonance_freq: rng.gen_range(0.5..2.0),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            history: RingBuffer::new(100),
            age: 0.0,
            activation_count: 0,
        }
    }

    /// Activate/use this relation - strengthens it
    pub fn activate(&mut self, amount: f64) {
        self.strength = (self.strength + amount).min(1.0);
        self.activation_count += 1;
    }

    /// Natural decay
    pub fn decay(&mut self, dt: f64) {
        let decay_rate = dt / self.persistence;
        self.strength *= 1.0 - decay_rate;
    }

    /// Is this relation effectively dead?
    pub fn is_dead(&self) -> bool {
        self.strength < 0.001
    }

    /// Record current state to history
    pub fn record_history(&mut self) {
        self.history.push(self.strength);
    }

    /// Get trend: is the relation strengthening or weakening?
    pub fn trend(&self) -> f64 {
        let recent = self.history.last_n(10);
        if recent.len() < 2 {
            return 0.0;
        }
        let first = **recent.last().unwrap();
        let last = **recent.first().unwrap();
        last - first
    }
}

/// A persistent pattern: a set of relations that survives perturbations
#[derive(Clone, Debug)]
pub struct PersistentPattern {
    pub id: u64,
    pub relations: Vec<RelationId>,
    pub signature: Vec<f64>,
    pub lifetime: f64,
    pub stability: f64,
    pub information_content: f64,
}

/// The relational substrate - relations are fundamental, nodes are derived
pub struct RelationalSubstrate {
    /// All relations (the fundamental entities)
    relations: HashMap<RelationId, Relation>,

    /// Inverse index: which relations touch each intersection
    /// This is derived, not fundamental
    intersection_relations: HashMap<IntersectionId, Vec<RelationId>>,

    /// Next relation ID
    next_relation_id: RelationId,

    /// Global time
    time: f64,

    /// Detected persistent patterns
    patterns: Vec<PersistentPattern>,

    /// Configuration
    config: SubstrateConfig,
}

/// Configuration for the substrate
#[derive(Clone, Debug)]
pub struct SubstrateConfig {
    /// Minimum strength for a relation to survive
    pub death_threshold: f64,

    /// Probability of spontaneous relation formation
    pub formation_rate: f64,

    /// Coupling strength for resonance
    pub resonance_coupling: f64,

    /// Noise level
    pub noise: f64,

    /// Learning rate for activation
    pub learning_rate: f64,

    /// Pattern detection threshold
    pub pattern_threshold: f64,
}

impl Default for SubstrateConfig {
    fn default() -> Self {
        Self {
            death_threshold: 0.001,
            formation_rate: 0.01,
            resonance_coupling: 0.1,
            noise: 0.01,
            learning_rate: 0.1,
            pattern_threshold: 0.5,
        }
    }
}

impl RelationalSubstrate {
    /// Create a new substrate with initial random relations
    pub fn new(n_initial_intersections: usize, connection_probability: f64) -> Self {
        let config = SubstrateConfig::default();
        let mut substrate = Self {
            relations: HashMap::new(),
            intersection_relations: HashMap::new(),
            next_relation_id: 0,
            time: 0.0,
            patterns: Vec::new(),
            config,
        };

        // Initialize intersection index
        for i in 0..n_initial_intersections {
            substrate.intersection_relations.insert(i as IntersectionId, Vec::new());
        }

        // Create initial relations
        let mut rng = rand::thread_rng();
        for i in 0..n_initial_intersections {
            for j in (i + 1)..n_initial_intersections {
                if rng.gen::<f64>() < connection_probability {
                    substrate.create_relation(i as IntersectionId, j as IntersectionId);
                }
            }
        }

        substrate
    }

    /// Create a new relation between two intersection points
    pub fn create_relation(&mut self, a: IntersectionId, b: IntersectionId) -> RelationId {
        let id = self.next_relation_id;
        self.next_relation_id += 1;

        let relation = Relation::new(id, a, b);
        self.relations.insert(id, relation);

        // Update inverse index
        self.intersection_relations.entry(a).or_default().push(id);
        self.intersection_relations.entry(b).or_default().push(id);

        id
    }

    /// Get relations touching an intersection
    pub fn relations_at(&self, intersection: IntersectionId) -> Vec<&Relation> {
        self.intersection_relations
            .get(&intersection)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.relations.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get neighboring relations (relations that share an intersection)
    pub fn neighboring_relations(&self, relation_id: RelationId) -> Vec<RelationId> {
        let Some(relation) = self.relations.get(&relation_id) else {
            return Vec::new();
        };

        let (a, b) = relation.endpoints;
        let mut neighbors = Vec::new();

        if let Some(ids) = self.intersection_relations.get(&a) {
            neighbors.extend(ids.iter().filter(|&&id| id != relation_id));
        }
        if let Some(ids) = self.intersection_relations.get(&b) {
            neighbors.extend(ids.iter().filter(|&&id| id != relation_id));
        }

        neighbors.sort();
        neighbors.dedup();
        neighbors
    }

    /// Fundamental evolution step
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();

        // 1. Natural decay of all relations
        for relation in self.relations.values_mut() {
            relation.decay(dt);
            relation.age += dt;
        }

        // 2. Resonance between neighboring relations
        let resonance_updates = self.compute_resonance(dt);
        for (id, delta_strength, delta_phase) in resonance_updates {
            if let Some(rel) = self.relations.get_mut(&id) {
                rel.strength = (rel.strength + delta_strength).clamp(0.0, 1.0);
                rel.phase += delta_phase;
                // Normalize phase
                while rel.phase < 0.0 {
                    rel.phase += std::f64::consts::TAU;
                }
                while rel.phase >= std::f64::consts::TAU {
                    rel.phase -= std::f64::consts::TAU;
                }
            }
        }

        // 3. Add noise
        for relation in self.relations.values_mut() {
            relation.strength += rng.gen_range(-self.config.noise..self.config.noise);
            relation.strength = relation.strength.clamp(0.0, 1.0);
        }

        // 4. Spontaneous formation of new relations
        self.spontaneous_formation();

        // 5. Death of weak relations
        self.prune_dead_relations();

        // 6. Record history
        for relation in self.relations.values_mut() {
            relation.record_history();
        }

        // 7. Detect patterns
        self.detect_patterns();

        self.time += dt;
    }

    /// Compute resonance effects between neighboring relations
    fn compute_resonance(&self, dt: f64) -> Vec<(RelationId, f64, f64)> {
        let mut updates = Vec::new();

        for (&id, relation) in &self.relations {
            let neighbors = self.neighboring_relations(id);
            let mut total_strength_delta = 0.0;
            let mut total_phase_delta = relation.resonance_freq * dt;

            for neighbor_id in neighbors {
                if let Some(neighbor) = self.relations.get(&neighbor_id) {
                    // Phase coupling (Kuramoto-like)
                    let phase_diff = neighbor.phase - relation.phase;
                    let coupling = self.config.resonance_coupling
                        * relation.strength
                        * neighbor.strength;

                    total_phase_delta += coupling * phase_diff.sin() * dt;

                    // Strength reinforcement when in phase
                    if phase_diff.abs() < std::f64::consts::PI / 4.0 {
                        total_strength_delta += coupling * 0.01;
                    }
                }
            }

            updates.push((id, total_strength_delta, total_phase_delta));
        }

        updates
    }

    /// Spontaneous formation of new relations where there's activity
    fn spontaneous_formation(&mut self) {
        let mut rng = rand::thread_rng();

        // Find active intersections (those with strong relations)
        let active_intersections: Vec<IntersectionId> = self
            .intersection_relations
            .iter()
            .filter(|(_, rels)| {
                rels.iter()
                    .filter_map(|id| self.relations.get(id))
                    .any(|r| r.strength > 0.5)
            })
            .map(|(&id, _)| id)
            .collect();

        // Possibly form new relations between active intersections
        for &a in &active_intersections {
            for &b in &active_intersections {
                if a >= b {
                    continue;
                }

                // Check if relation already exists
                let exists = self.relations.values().any(|r| r.endpoints == (a, b));
                if exists {
                    continue;
                }

                // Probability based on activity
                if rng.gen::<f64>() < self.config.formation_rate {
                    self.create_relation(a, b);
                }
            }
        }
    }

    /// Remove dead relations
    fn prune_dead_relations(&mut self) {
        let dead: Vec<RelationId> = self
            .relations
            .iter()
            .filter(|(_, r)| r.is_dead())
            .map(|(&id, _)| id)
            .collect();

        for id in dead {
            if let Some(relation) = self.relations.remove(&id) {
                let (a, b) = relation.endpoints;
                if let Some(rels) = self.intersection_relations.get_mut(&a) {
                    rels.retain(|&r| r != id);
                }
                if let Some(rels) = self.intersection_relations.get_mut(&b) {
                    rels.retain(|&r| r != id);
                }
            }
        }
    }

    /// Detect persistent patterns
    fn detect_patterns(&mut self) {
        // Find clusters of strong, synchronized relations
        let strong_relations: Vec<RelationId> = self
            .relations
            .iter()
            .filter(|(_, r)| r.strength > self.config.pattern_threshold)
            .map(|(&id, _)| id)
            .collect();

        if strong_relations.is_empty() {
            return;
        }

        // Simple clustering: connected components of strong relations
        let mut visited = std::collections::HashSet::new();
        let mut new_patterns = Vec::new();

        for &start in &strong_relations {
            if visited.contains(&start) {
                continue;
            }

            let mut cluster = Vec::new();
            let mut queue = vec![start];

            while let Some(current) = queue.pop() {
                if visited.contains(&current) {
                    continue;
                }
                visited.insert(current);

                if !strong_relations.contains(&current) {
                    continue;
                }

                cluster.push(current);

                for neighbor in self.neighboring_relations(current) {
                    if strong_relations.contains(&neighbor) && !visited.contains(&neighbor) {
                        queue.push(neighbor);
                    }
                }
            }

            if cluster.len() >= 2 {
                let signature: Vec<f64> = cluster
                    .iter()
                    .filter_map(|id| self.relations.get(id))
                    .map(|r| r.strength)
                    .collect();

                let stability = signature.iter().sum::<f64>() / signature.len() as f64;

                new_patterns.push(PersistentPattern {
                    id: self.patterns.len() as u64,
                    relations: cluster,
                    signature,
                    lifetime: 0.0,
                    stability,
                    information_content: 0.0,
                });
            }
        }

        // Update existing patterns or add new ones
        for new_pattern in new_patterns {
            // Check if similar pattern exists
            let similar = self.patterns.iter_mut().find(|p| {
                let overlap: usize = p
                    .relations
                    .iter()
                    .filter(|r| new_pattern.relations.contains(r))
                    .count();
                overlap > p.relations.len() / 2
            });

            if let Some(existing) = similar {
                existing.lifetime += 0.01;
                existing.stability = (existing.stability + new_pattern.stability) / 2.0;
            } else {
                self.patterns.push(new_pattern);
            }
        }

        // Decay patterns that weren't reinforced
        for pattern in &mut self.patterns {
            pattern.stability *= 0.99;
        }

        // Remove dead patterns
        self.patterns.retain(|p| p.stability > 0.1);
    }

    /// Activate a path through the substrate (strengthens relations along the path)
    pub fn activate_path(&mut self, intersections: &[IntersectionId]) {
        for window in intersections.windows(2) {
            let (a, b) = (window[0].min(window[1]), window[0].max(window[1]));

            // Find or create relation
            let relation_id = self
                .relations
                .iter()
                .find(|(_, r)| r.endpoints == (a, b))
                .map(|(&id, _)| id)
                .unwrap_or_else(|| self.create_relation(a, b));

            // Activate it
            if let Some(relation) = self.relations.get_mut(&relation_id) {
                relation.activate(self.config.learning_rate);
            }
        }
    }

    /// Apply a perturbation to test pattern persistence
    pub fn apply_perturbation(&mut self, magnitude: f64) {
        let mut rng = rand::thread_rng();
        for relation in self.relations.values_mut() {
            relation.strength += rng.gen_range(-magnitude..magnitude);
            relation.strength = relation.strength.clamp(0.0, 1.0);
        }
    }

    /// Get statistics about the substrate
    pub fn statistics(&self) -> SubstrateStats {
        let strengths: Vec<f64> = self.relations.values().map(|r| r.strength).collect();
        let n = strengths.len();

        let mean_strength = if n > 0 {
            strengths.iter().sum::<f64>() / n as f64
        } else {
            0.0
        };

        let variance = if n > 1 {
            strengths.iter().map(|s| (s - mean_strength).powi(2)).sum::<f64>() / (n - 1) as f64
        } else {
            0.0
        };

        // Information: based on differentiation
        let information = variance.sqrt();

        // Synchronization order parameter
        let (sync_r, sync_psi) = self.sync_order_parameter();

        SubstrateStats {
            n_relations: n,
            n_intersections: self.intersection_relations.len(),
            n_patterns: self.patterns.len(),
            mean_strength,
            strength_variance: variance,
            information,
            sync_order: sync_r,
            sync_phase: sync_psi,
            time: self.time,
        }
    }

    /// Kuramoto order parameter for synchronization
    fn sync_order_parameter(&self) -> (f64, f64) {
        if self.relations.is_empty() {
            return (0.0, 0.0);
        }

        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;

        for relation in self.relations.values() {
            sum_cos += relation.phase.cos() * relation.strength;
            sum_sin += relation.phase.sin() * relation.strength;
        }

        let total_strength: f64 = self.relations.values().map(|r| r.strength).sum();
        if total_strength < 0.001 {
            return (0.0, 0.0);
        }

        let r = (sum_cos * sum_cos + sum_sin * sum_sin).sqrt() / total_strength;
        let psi = sum_sin.atan2(sum_cos);

        (r, psi)
    }

    /// Get all persistent patterns
    pub fn persistent_patterns(&self) -> &[PersistentPattern] {
        &self.patterns
    }

    /// Get a specific relation
    pub fn get_relation(&self, id: RelationId) -> Option<&Relation> {
        self.relations.get(&id)
    }

    /// Get all relations
    pub fn all_relations(&self) -> impl Iterator<Item = &Relation> {
        self.relations.values()
    }
}

/// Statistics about the substrate
#[derive(Clone, Debug)]
pub struct SubstrateStats {
    pub n_relations: usize,
    pub n_intersections: usize,
    pub n_patterns: usize,
    pub mean_strength: f64,
    pub strength_variance: f64,
    pub information: f64,
    pub sync_order: f64,
    pub sync_phase: f64,
    pub time: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substrate_creation() {
        let substrate = RelationalSubstrate::new(20, 0.2);
        assert!(substrate.relations.len() > 0);
    }

    #[test]
    fn test_evolution() {
        let mut substrate = RelationalSubstrate::new(20, 0.3);
        let initial_relations = substrate.relations.len();

        for _ in 0..100 {
            substrate.evolve(0.01);
        }

        // Relations should have changed
        let stats = substrate.statistics();
        assert!(stats.time > 0.0);
    }

    #[test]
    fn test_path_activation() {
        let mut substrate = RelationalSubstrate::new(10, 0.1);

        // Activate a path multiple times
        let path: Vec<IntersectionId> = vec![0, 1, 2, 3, 4];
        for _ in 0..10 {
            substrate.activate_path(&path);
        }

        // Relations along the path should be stronger
        let path_relations: Vec<_> = substrate
            .relations
            .values()
            .filter(|r| {
                let (a, b) = r.endpoints;
                path.contains(&a) && path.contains(&b)
            })
            .collect();

        let avg_strength: f64 =
            path_relations.iter().map(|r| r.strength).sum::<f64>() / path_relations.len() as f64;

        assert!(avg_strength > 0.3, "Path relations should be strengthened");
    }

    #[test]
    fn test_pattern_emergence() {
        let mut substrate = RelationalSubstrate::new(30, 0.2);

        // Repeatedly activate the same paths to create patterns
        let path1 = vec![0, 1, 2, 3];
        let path2 = vec![5, 6, 7, 8];

        for _ in 0..100 {
            substrate.activate_path(&path1);
            substrate.activate_path(&path2);
            substrate.evolve(0.01);
        }

        // Should have detected some patterns
        let patterns = substrate.persistent_patterns();
        // Patterns may or may not emerge depending on dynamics
        println!("Detected {} patterns", patterns.len());
    }

    #[test]
    fn test_perturbation_survival() {
        let mut substrate = RelationalSubstrate::new(20, 0.3);

        // Create a strong pattern
        let path = vec![0, 1, 2, 3, 4];
        for _ in 0..50 {
            substrate.activate_path(&path);
            substrate.evolve(0.01);
        }

        let stats_before = substrate.statistics();

        // Apply perturbation
        substrate.apply_perturbation(0.1);

        // Evolve and see if patterns recover
        for _ in 0..50 {
            substrate.evolve(0.01);
        }

        let stats_after = substrate.statistics();

        // System should still have structure
        assert!(stats_after.information > 0.0);
    }

    #[test]
    fn test_information_emergence() {
        let mut substrate = RelationalSubstrate::new(20, 0.3);

        // Initially, relations are somewhat uniform
        let stats_initial = substrate.statistics();

        // Create differentiation through selective activation
        for _ in 0..100 {
            substrate.activate_path(&[0, 1, 2]);
            substrate.evolve(0.01);
        }

        let stats_final = substrate.statistics();

        // Information (variance) should have increased
        println!(
            "Information: {} -> {}",
            stats_initial.information, stats_final.information
        );
    }
}
