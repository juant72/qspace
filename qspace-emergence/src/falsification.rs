//! Experiment 4: Falsification Tests
//!
//! The most dangerous moment in science is when a hypothesis fits too well
//! within its own framework. Now we try to DESTROY the theory.
//!
//! Critical Tests:
//! 1. Remove EXPECTATION - Does quantum_score collapse?
//! 2. Remove MEMORY entirely - Do long-range correlations disappear?
//! 3. Remove HISTORY but keep structure - What survives?
//!
//! If these tests don't break the results, the theory is stronger.
//! If they do break it, we learn which components are CAUSAL vs incidental.

use std::collections::HashMap;
use rand::Rng;

/// Minimal signature - NO expectation
#[derive(Clone, Debug)]
pub struct SignatureNoExpectation {
    pub accumulated: f64,
    pub momentum: f64,
    pub variance: f64,
    pub peak: f64,
    pub trough: f64,
}

impl Default for SignatureNoExpectation {
    fn default() -> Self {
        Self {
            accumulated: 0.0,
            momentum: 0.0,
            variance: 0.0,
            peak: 0.0,
            trough: 1.0,
        }
    }
}

impl SignatureNoExpectation {
    pub fn observe(&mut self, value: f64, prev_value: f64) {
        let alpha = 0.1;
        self.accumulated = self.accumulated * (1.0 - alpha) + value * alpha;
        let new_momentum = value - prev_value;
        self.momentum = self.momentum * 0.9 + new_momentum * 0.1;
        let delta = value - self.accumulated;
        self.variance = self.variance * 0.95 + delta * delta * 0.05;
        if value > self.peak { self.peak = value; }
        if value < self.trough { self.trough = value; }
    }
    
    pub fn similarity(&self, other: &SignatureNoExpectation) -> f64 {
        let d_acc = (self.accumulated - other.accumulated).abs();
        let d_mom = (self.momentum - other.momentum).abs();
        let d_var = (self.variance - other.variance).abs();
        1.0 / (1.0 + d_acc + d_mom + d_var)
    }
}

/// Atom WITHOUT expectation
#[derive(Clone, Debug)]
pub struct AtomNoExpectation {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub memory: SignatureNoExpectation,
    pub frequency: f64,
    prev_strength: f64,
}

impl AtomNoExpectation {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let strength = rng.gen_range(0.1..0.5);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            memory: SignatureNoExpectation::default(),
            frequency: rng.gen_range(0.5..2.0),
            prev_strength: strength,
        }
    }
    
    pub fn remember(&mut self) {
        self.memory.observe(self.strength, self.prev_strength);
        self.prev_strength = self.strength;
    }
    
    pub fn persistence(&self) -> f64 {
        1.0 / (1.0 + self.memory.variance.sqrt() * 10.0)
    }
}

/// Atom with NO MEMORY at all (memoryless)
#[derive(Clone, Debug)]
pub struct MemorylessAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
}

impl MemorylessAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: rng.gen_range(0.1..0.5),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
        }
    }
}

/// Configuration for falsification tests
#[derive(Clone, Debug)]
pub struct FalsificationConfig {
    pub resonance_coupling: f64,
    pub decay_rate: f64,
    pub noise: f64,
}

impl Default for FalsificationConfig {
    fn default() -> Self {
        Self {
            resonance_coupling: 0.183,
            decay_rate: 0.0967,
            noise: 0.0123,
        }
    }
}

/// Substrate WITHOUT expectation
pub struct SubstrateNoExpectation {
    atoms: HashMap<u64, AtomNoExpectation>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: FalsificationConfig,
}

impl SubstrateNoExpectation {
    pub fn new(n_intersections: usize, connection_prob: f64, config: FalsificationConfig) -> Self {
        let mut substrate = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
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
        let atom = AtomNoExpectation::new(id, a, b);
        self.atoms.insert(id, atom);
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        id
    }
    
    fn get_neighbors(&self, atom_id: u64) -> Vec<u64> {
        let Some(atom) = self.atoms.get(&atom_id) else { return Vec::new(); };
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
        
        for atom in self.atoms.values_mut() {
            atom.remember();
        }
        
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
                        
                        // NO expectation-based coupling here!
                        // Just basic resonance
                        delta_strength += coupling * 0.005;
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
        
        for atom in self.atoms.values_mut() {
            let effective_decay = self.config.decay_rate * (1.0 - atom.persistence() * 0.9);
            atom.strength *= 1.0 - effective_decay * dt;
            atom.strength += rng.gen_range(-self.config.noise..self.config.noise);
            atom.strength = atom.strength.clamp(0.0, 1.0);
        }
        
        let dead: Vec<u64> = self.atoms.iter()
            .filter(|(_, a)| a.strength < 0.001)
            .map(|(&id, _)| id)
            .collect();
        
        for id in dead {
            if let Some(atom) = self.atoms.remove(&id) {
                let (a, b) = atom.endpoints;
                if let Some(v) = self.intersections.get_mut(&a) { v.retain(|&x| x != id); }
                if let Some(v) = self.intersections.get_mut(&b) { v.retain(|&x| x != id); }
            }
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
    
    pub fn measure(&self) -> (f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0); }
        
        let sync = self.sync_order();
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n as f64;
        let variance = strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64;
        let diff = variance.sqrt();
        let corr = self.long_range_correlation();
        let quantum = self.quantum_score(sync, diff, corr);
        
        (sync, diff, corr, quantum)
    }
    
    fn sync_order(&self) -> f64 {
        if self.atoms.is_empty() { return 0.0; }
        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;
        let mut total = 0.0;
        for atom in self.atoms.values() {
            sum_cos += atom.phase.cos() * atom.strength;
            sum_sin += atom.phase.sin() * atom.strength;
            total += atom.strength;
        }
        if total < 1e-10 { return 0.0; }
        (sum_cos.powi(2) + sum_sin.powi(2)).sqrt() / total
    }
    
    fn long_range_correlation(&self) -> f64 {
        let atoms: Vec<&AtomNoExpectation> = self.atoms.values().collect();
        let mut correlations = Vec::new();
        
        for (i, a1) in atoms.iter().enumerate() {
            for a2 in atoms.iter().skip(i + 1) {
                let shares = a1.endpoints.0 == a2.endpoints.0
                    || a1.endpoints.0 == a2.endpoints.1
                    || a1.endpoints.1 == a2.endpoints.0
                    || a1.endpoints.1 == a2.endpoints.1;
                
                if !shares {
                    let sim = a1.memory.similarity(&a2.memory);
                    correlations.push(sim);
                }
            }
        }
        
        if correlations.is_empty() { 0.0 }
        else { correlations.iter().sum::<f64>() / correlations.len() as f64 }
    }
    
    fn quantum_score(&self, sync: f64, diff: f64, corr: f64) -> f64 {
        let mean = (sync + diff + corr) / 3.0;
        let balance = 1.0 - ((sync - mean).abs() + (diff - mean).abs() + (corr - mean).abs()) / 3.0;
        let presence = (sync.min(0.5) + diff.min(0.3) + corr.min(0.5)) / 1.3;
        let mid_range = self.atoms.values()
            .filter(|a| a.strength > 0.3 && a.strength < 0.7)
            .count() as f64 / self.atoms.len().max(1) as f64;
        (balance * 0.4 + presence * 0.4 + mid_range * 0.2).min(1.0)
    }
}

/// Substrate with NO MEMORY at all
pub struct MemorylessSubstrate {
    atoms: HashMap<u64, MemorylessAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: FalsificationConfig,
}

impl MemorylessSubstrate {
    pub fn new(n_intersections: usize, connection_prob: f64, config: FalsificationConfig) -> Self {
        let mut substrate = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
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
        let atom = MemorylessAtom::new(id, a, b);
        self.atoms.insert(id, atom);
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        id
    }
    
    fn get_neighbors(&self, atom_id: u64) -> Vec<u64> {
        let Some(atom) = self.atoms.get(&atom_id) else { return Vec::new(); };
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
        
        // NO memory update - atoms are memoryless
        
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
                        delta_strength += coupling * 0.005;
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
        
        // Fixed decay (no persistence modulation - no memory!)
        for atom in self.atoms.values_mut() {
            atom.strength *= 1.0 - self.config.decay_rate * dt;
            atom.strength += rng.gen_range(-self.config.noise..self.config.noise);
            atom.strength = atom.strength.clamp(0.0, 1.0);
        }
        
        let dead: Vec<u64> = self.atoms.iter()
            .filter(|(_, a)| a.strength < 0.001)
            .map(|(&id, _)| id)
            .collect();
        
        for id in dead {
            if let Some(atom) = self.atoms.remove(&id) {
                let (a, b) = atom.endpoints;
                if let Some(v) = self.intersections.get_mut(&a) { v.retain(|&x| x != id); }
                if let Some(v) = self.intersections.get_mut(&b) { v.retain(|&x| x != id); }
            }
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
    
    pub fn measure(&self) -> (f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0); }
        
        let sync = self.sync_order();
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n as f64;
        let variance = strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64;
        let diff = variance.sqrt();
        
        // For memoryless: correlation based on current state only
        let corr = self.instantaneous_correlation();
        let quantum = self.quantum_score(sync, diff, corr);
        
        (sync, diff, corr, quantum)
    }
    
    fn sync_order(&self) -> f64 {
        if self.atoms.is_empty() { return 0.0; }
        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;
        let mut total = 0.0;
        for atom in self.atoms.values() {
            sum_cos += atom.phase.cos() * atom.strength;
            sum_sin += atom.phase.sin() * atom.strength;
            total += atom.strength;
        }
        if total < 1e-10 { return 0.0; }
        (sum_cos.powi(2) + sum_sin.powi(2)).sqrt() / total
    }
    
    fn instantaneous_correlation(&self) -> f64 {
        // Without memory, correlation is just instantaneous strength similarity
        let atoms: Vec<&MemorylessAtom> = self.atoms.values().collect();
        let mut correlations = Vec::new();
        
        for (i, a1) in atoms.iter().enumerate() {
            for a2 in atoms.iter().skip(i + 1) {
                let shares = a1.endpoints.0 == a2.endpoints.0
                    || a1.endpoints.0 == a2.endpoints.1
                    || a1.endpoints.1 == a2.endpoints.0
                    || a1.endpoints.1 == a2.endpoints.1;
                
                if !shares {
                    // Simple strength correlation
                    let sim = 1.0 - (a1.strength - a2.strength).abs();
                    correlations.push(sim);
                }
            }
        }
        
        if correlations.is_empty() { 0.0 }
        else { correlations.iter().sum::<f64>() / correlations.len() as f64 }
    }
    
    fn quantum_score(&self, sync: f64, diff: f64, corr: f64) -> f64 {
        let mean = (sync + diff + corr) / 3.0;
        let balance = 1.0 - ((sync - mean).abs() + (diff - mean).abs() + (corr - mean).abs()) / 3.0;
        let presence = (sync.min(0.5) + diff.min(0.3) + corr.min(0.5)) / 1.3;
        let mid_range = self.atoms.values()
            .filter(|a| a.strength > 0.3 && a.strength < 0.7)
            .count() as f64 / self.atoms.len().max(1) as f64;
        (balance * 0.4 + presence * 0.4 + mid_range * 0.2).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_no_expectation_substrate() {
        let config = FalsificationConfig::default();
        let mut substrate = SubstrateNoExpectation::new(30, 0.2, config);
        for _ in 0..100 {
            substrate.evolve(0.01);
        }
        let (sync, diff, corr, quantum) = substrate.measure();
        assert!(sync >= 0.0 && quantum >= 0.0);
    }
    
    #[test]
    fn test_memoryless_substrate() {
        let config = FalsificationConfig::default();
        let mut substrate = MemorylessSubstrate::new(30, 0.2, config);
        for _ in 0..100 {
            substrate.evolve(0.01);
        }
        let (sync, diff, corr, quantum) = substrate.measure();
        assert!(sync >= 0.0 && quantum >= 0.0);
    }
}
