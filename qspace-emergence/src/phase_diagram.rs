//! Phase Diagram Explorer
//!
//! Searching for the region where quantum-like behavior emerges.
//!
//! Hypothesis (Relational Equilibrium Principle):
//!
//! A system develops emergent quantum properties when it simultaneously maintains:
//! 1. Sufficient PERSISTENCE to conserve structure
//! 2. Sufficient DIFFERENTIATION to preserve information  
//! 3. Sufficient CORRELATION to allow global coherence
//!
//! None of the three can completely dominate.
//!
//! If we find a stable region where Quantum Score is maximum AND
//! Synchronization ≈ Differentiation ≈ Correlation, then we have
//! computational evidence that quantum behaviors can emerge from
//! a network of relations with memory, without introducing qubits
//! as fundamental entities.

use std::collections::HashMap;
use rand::Rng;

/// Compressed memory signature (not a linear history)
/// Nature rarely stores complete records - it stores accumulated effects
#[derive(Clone, Debug)]
pub struct MemorySignature {
    /// Accumulated strength (integral of history)
    pub accumulated: f64,
    
    /// Momentum (derivative-like: recent trend)
    pub momentum: f64,
    
    /// Variance (second moment: stability measure)
    pub variance: f64,
    
    /// Skewness (third moment: asymmetry)
    pub skewness: f64,
    
    /// Peak value ever reached
    pub peak: f64,
    
    /// Trough value ever reached  
    pub trough: f64,
    
    /// Number of direction changes (complexity measure)
    pub reversals: u32,
    
    /// Expectation: predicted next value based on pattern
    pub expectation: f64,
}

impl Default for MemorySignature {
    fn default() -> Self {
        Self {
            accumulated: 0.0,
            momentum: 0.0,
            variance: 0.0,
            skewness: 0.0,
            peak: 0.0,
            trough: 1.0,
            reversals: 0,
            expectation: 0.5,
        }
    }
}

impl MemorySignature {
    /// Update signature with new observation (compressed update)
    pub fn observe(&mut self, value: f64, prev_value: f64) {
        // Exponential moving average for accumulated
        let alpha = 0.1;
        self.accumulated = self.accumulated * (1.0 - alpha) + value * alpha;
        
        // Momentum as smoothed derivative
        let new_momentum = value - prev_value;
        self.momentum = self.momentum * 0.9 + new_momentum * 0.1;
        
        // Online variance update (Welford's algorithm simplified)
        let delta = value - self.accumulated;
        self.variance = self.variance * 0.95 + delta * delta * 0.05;
        
        // Skewness approximation
        self.skewness = self.skewness * 0.95 + delta * delta * delta * 0.05;
        
        // Peak and trough
        if value > self.peak {
            self.peak = value;
        }
        if value < self.trough {
            self.trough = value;
        }
        
        // Count reversals
        if (new_momentum > 0.01 && self.momentum < -0.01) 
            || (new_momentum < -0.01 && self.momentum > 0.01) {
            self.reversals += 1;
        }
        
        // Update expectation (simple linear extrapolation)
        self.expectation = value + self.momentum;
        self.expectation = self.expectation.clamp(0.0, 1.0);
    }
    
    /// Similarity between two signatures
    pub fn similarity(&self, other: &MemorySignature) -> f64 {
        let d_acc = (self.accumulated - other.accumulated).abs();
        let d_mom = (self.momentum - other.momentum).abs();
        let d_var = (self.variance - other.variance).abs();
        let d_exp = (self.expectation - other.expectation).abs();
        
        1.0 / (1.0 + d_acc + d_mom + d_var + d_exp)
    }
}

/// The refined conceptual atom: relation with compressed memory
#[derive(Clone, Debug)]
pub struct ConceptualAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    
    /// Current state
    pub strength: f64,
    pub phase: f64,
    
    /// Compressed memory (not linear history)
    pub memory: MemorySignature,
    
    /// Natural frequency
    pub frequency: f64,
    
    /// Previous strength (for derivative)
    prev_strength: f64,
}

impl ConceptualAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let strength = rng.gen_range(0.1..0.5);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            memory: MemorySignature::default(),
            frequency: rng.gen_range(0.5..2.0),
            prev_strength: strength,
        }
    }
    
    /// Update memory with current state
    pub fn remember(&mut self) {
        self.memory.observe(self.strength, self.prev_strength);
        self.prev_strength = self.strength;
    }
    
    /// Get expectation (what this relation "expects" to happen)
    pub fn expectation(&self) -> f64 {
        self.memory.expectation
    }
    
    /// Persistence derived from memory
    pub fn persistence(&self) -> f64 {
        // Low variance = high persistence
        1.0 / (1.0 + self.memory.variance.sqrt() * 10.0)
    }
}

/// Phase diagram point
#[derive(Clone, Debug)]
pub struct PhasePoint {
    pub sync: f64,
    pub diff: f64,
    pub corr: f64,
    pub quantum_score: f64,
    pub config: PhaseConfig,
}

/// Configuration for a phase point
#[derive(Clone, Debug)]
pub struct PhaseConfig {
    pub resonance_coupling: f64,
    pub decay_rate: f64,
    pub noise: f64,
}

/// Phase diagram substrate
pub struct PhaseDiagramSubstrate {
    atoms: HashMap<u64, ConceptualAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: PhaseConfig,
    time: f64,
}

impl PhaseDiagramSubstrate {
    pub fn new(n_intersections: usize, connection_prob: f64, config: PhaseConfig) -> Self {
        let mut substrate = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
            time: 0.0,
        };
        
        for i in 0..n_intersections {
            substrate.intersections.insert(i as u64, Vec::new());
        }
        
        let mut rng = rand::thread_rng();
        for i in 0..n_intersections {
            for j in (i+1)..n_intersections {
                if rng.gen::<f64>() < connection_prob {
                    substrate.create_atom(i as u64, j as u64);
                }
            }
        }
        
        substrate
    }
    
    fn create_atom(&mut self, a: u64, b: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        
        let atom = ConceptualAtom::new(id, a, b);
        self.atoms.insert(id, atom);
        
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        
        id
    }
    
    fn get_neighbors(&self, atom_id: u64) -> Vec<u64> {
        let Some(atom) = self.atoms.get(&atom_id) else {
            return Vec::new();
        };
        
        let (a, b) = atom.endpoints;
        let mut neighbors = Vec::new();
        
        if let Some(ids) = self.intersections.get(&a) {
            neighbors.extend(ids.iter().filter(|&&id| id != atom_id));
        }
        if let Some(ids) = self.intersections.get(&b) {
            neighbors.extend(ids.iter().filter(|&&id| id != atom_id));
        }
        
        neighbors.sort();
        neighbors.dedup();
        neighbors
    }
    
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();
        
        // Remember current state
        for atom in self.atoms.values_mut() {
            atom.remember();
        }
        
        // Resonance dynamics
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys()
            .map(|&id| {
                let atom = &self.atoms[&id];
                let neighbors = self.get_neighbors(id);
                
                let mut delta_phase = atom.frequency * dt;
                let mut delta_strength = 0.0;
                
                for neighbor_id in neighbors {
                    if let Some(neighbor) = self.atoms.get(&neighbor_id) {
                        let phase_diff = neighbor.phase - atom.phase;
                        let coupling = self.config.resonance_coupling 
                            * atom.strength * neighbor.strength;
                        
                        delta_phase += coupling * phase_diff.sin() * dt;
                        
                        // Expectation-based coupling: atoms with similar expectations attract
                        let exp_diff = (atom.expectation() - neighbor.expectation()).abs();
                        if exp_diff < 0.2 {
                            delta_strength += coupling * 0.01;
                        }
                    }
                }
                
                (id, delta_strength, delta_phase)
            })
            .collect();
        
        for (id, ds, dp) in updates {
            if let Some(atom) = self.atoms.get_mut(&id) {
                atom.strength = (atom.strength + ds).clamp(0.0, 1.0);
                atom.phase = (atom.phase + dp) % std::f64::consts::TAU;
            }
        }
        
        // Decay (persistence-dependent)
        for atom in self.atoms.values_mut() {
            let effective_decay = self.config.decay_rate * (1.0 - atom.persistence() * 0.9);
            atom.strength *= 1.0 - effective_decay * dt;
        }
        
        // Noise
        for atom in self.atoms.values_mut() {
            atom.strength += rng.gen_range(-self.config.noise..self.config.noise);
            atom.strength = atom.strength.clamp(0.0, 1.0);
        }
        
        // Prune dead atoms
        let dead: Vec<u64> = self.atoms.iter()
            .filter(|(_, a)| a.strength < 0.001)
            .map(|(&id, _)| id)
            .collect();
        
        for id in dead {
            if let Some(atom) = self.atoms.remove(&id) {
                let (a, b) = atom.endpoints;
                if let Some(v) = self.intersections.get_mut(&a) {
                    v.retain(|&x| x != id);
                }
                if let Some(v) = self.intersections.get_mut(&b) {
                    v.retain(|&x| x != id);
                }
            }
        }
        
        self.time += dt;
    }
    
    /// Measure the three key variables
    pub fn measure(&self) -> (f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 {
            return (0.0, 0.0, 0.0, 0.0);
        }
        
        // Synchronization (order parameter)
        let sync = self.sync_order();
        
        // Differentiation (variance of strengths)
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n as f64;
        let variance = strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64;
        let diff = variance.sqrt();
        
        // Correlation (long-range)
        let corr = self.long_range_correlation();
        
        // Quantum score
        let quantum = self.quantum_score(sync, diff, corr);
        
        (sync, diff, corr, quantum)
    }
    
    fn sync_order(&self) -> f64 {
        if self.atoms.is_empty() {
            return 0.0;
        }
        
        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;
        let mut total = 0.0;
        
        for atom in self.atoms.values() {
            sum_cos += atom.phase.cos() * atom.strength;
            sum_sin += atom.phase.sin() * atom.strength;
            total += atom.strength;
        }
        
        if total < 1e-10 {
            return 0.0;
        }
        
        (sum_cos.powi(2) + sum_sin.powi(2)).sqrt() / total
    }
    
    fn long_range_correlation(&self) -> f64 {
        // Correlation between atoms that don't share endpoints
        let atoms: Vec<&ConceptualAtom> = self.atoms.values().collect();
        let mut correlations = Vec::new();
        
        for (i, a1) in atoms.iter().enumerate() {
            for a2 in atoms.iter().skip(i + 1) {
                // Check if they share an endpoint
                let shares = a1.endpoints.0 == a2.endpoints.0
                    || a1.endpoints.0 == a2.endpoints.1
                    || a1.endpoints.1 == a2.endpoints.0
                    || a1.endpoints.1 == a2.endpoints.1;
                
                if !shares {
                    // Correlation based on memory signature similarity
                    let sim = a1.memory.similarity(&a2.memory);
                    correlations.push(sim);
                }
            }
        }
        
        if correlations.is_empty() {
            0.0
        } else {
            correlations.iter().sum::<f64>() / correlations.len() as f64
        }
    }
    
    fn quantum_score(&self, sync: f64, diff: f64, corr: f64) -> f64 {
        // Quantum behavior emerges when all three are balanced and present
        
        // Balance: how close are they to each other?
        let mean = (sync + diff + corr) / 3.0;
        let balance = 1.0 - ((sync - mean).abs() + (diff - mean).abs() + (corr - mean).abs()) / 3.0;
        
        // Presence: are all three non-trivial?
        let presence = (sync.min(0.5) + diff.min(0.3) + corr.min(0.5)) / 1.3;
        
        // Superposition-like: atoms in intermediate states
        let mid_range = self.atoms.values()
            .filter(|a| a.strength > 0.3 && a.strength < 0.7)
            .count() as f64 / self.atoms.len().max(1) as f64;
        
        // Interference-like: correlated atoms with opposite expectations
        let interference = self.measure_interference();
        
        (balance * 0.3 + presence * 0.3 + mid_range * 0.2 + interference * 0.2).min(1.0)
    }
    
    fn measure_interference(&self) -> f64 {
        let atoms: Vec<&ConceptualAtom> = self.atoms.values().collect();
        let mut interference_count = 0;
        let mut total_pairs = 0;
        
        for (i, a1) in atoms.iter().enumerate() {
            for a2 in atoms.iter().skip(i + 1) {
                let sim = a1.memory.similarity(&a2.memory);
                if sim > 0.5 {
                    total_pairs += 1;
                    // Interference: similar memory but opposite momentum
                    if a1.memory.momentum * a2.memory.momentum < 0.0 {
                        interference_count += 1;
                    }
                }
            }
        }
        
        if total_pairs == 0 {
            0.0
        } else {
            interference_count as f64 / total_pairs as f64
        }
    }
    
    pub fn activate_path(&mut self, path: &[u64], strength: f64) {
        for window in path.windows(2) {
            let (a, b) = (window[0].min(window[1]), window[0].max(window[1]));
            
            let atom_id = self.atoms.iter()
                .find(|(_, atom)| atom.endpoints == (a, b))
                .map(|(&id, _)| id)
                .unwrap_or_else(|| self.create_atom(a, b));
            
            if let Some(atom) = self.atoms.get_mut(&atom_id) {
                atom.strength = (atom.strength + strength).min(1.0);
            }
        }
    }
}

/// Run phase diagram exploration
pub fn explore_phase_diagram(
    n_points: usize,
    n_intersections: usize,
    connection_prob: f64,
    evolution_steps: usize,
) -> Vec<PhasePoint> {
    let mut rng = rand::thread_rng();
    let mut results = Vec::new();
    
    for _ in 0..n_points {
        // Random configuration
        let config = PhaseConfig {
            resonance_coupling: rng.gen_range(0.01..0.5),
            decay_rate: rng.gen_range(0.001..0.1),
            noise: rng.gen_range(0.001..0.1),
        };
        
        let mut substrate = PhaseDiagramSubstrate::new(
            n_intersections,
            connection_prob,
            config.clone(),
        );
        
        // Create some interacting paths
        let paths = vec![
            vec![0, 1, 2, 3, 4],
            vec![0, 1, 5, 6],
            vec![10, 11, 12, 13],
            vec![4, 6, 13],
        ];
        
        // Evolve with path activation
        for step in 0..evolution_steps {
            if step % 10 == 0 {
                for path in &paths {
                    substrate.activate_path(path, 0.05);
                }
            }
            substrate.evolve(0.01);
        }
        
        let (sync, diff, corr, quantum) = substrate.measure();
        
        results.push(PhasePoint {
            sync,
            diff,
            corr,
            quantum_score: quantum,
            config,
        });
    }
    
    results
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_signature() {
        let mut sig = MemorySignature::default();
        
        let mut prev = 0.5;
        for i in 0..100 {
            let value = 0.5 + 0.2 * (i as f64 * 0.1).sin();
            sig.observe(value, prev);
            prev = value;
        }
        
        assert!(sig.accumulated > 0.0);
        // Reversals may or may not occur depending on the signal
        // The important thing is that the signature is updated
        assert!(sig.peak >= sig.trough);
    }
    
    #[test]
    fn test_conceptual_atom() {
        let mut atom = ConceptualAtom::new(0, 1, 2);
        
        for _ in 0..50 {
            atom.strength = (atom.strength + 0.01).min(1.0);
            atom.remember();
        }
        
        assert!(atom.persistence() > 0.0);
        assert!(atom.expectation() > 0.0);
    }
    
    #[test]
    fn test_phase_diagram_substrate() {
        let config = PhaseConfig {
            resonance_coupling: 0.1,
            decay_rate: 0.01,
            noise: 0.02,
        };
        
        let mut substrate = PhaseDiagramSubstrate::new(30, 0.2, config);
        
        for _ in 0..100 {
            substrate.evolve(0.01);
        }
        
        let (sync, diff, corr, quantum) = substrate.measure();
        assert!(sync >= 0.0 && sync <= 1.0);
        assert!(diff >= 0.0);
        assert!(corr >= 0.0 && corr <= 1.0);
        assert!(quantum >= 0.0 && quantum <= 1.0);
    }
}
