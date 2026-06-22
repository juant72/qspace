//! Experiment 6: Possibilities vs Prediction
//!
//! The question: Is prediction fundamental, or is it a manifestation
//! of something deeper - the SPACE OF POSSIBILITIES itself?
//!
//! Two universes:
//! A) Possibilities Only - Relation knows possibilities, favors none
//! B) Possibilities + Prediction - Relation constrains which futures are likely
//!
//! If A ≈ B: Prediction is not fundamental, possibilities are
//! If B >> A: Prediction adds something essential beyond possibilities

use std::collections::HashMap;
use rand::Rng;

/// A relation defined by its space of possible futures
/// No prediction mechanism - just raw possibilities
#[derive(Clone, Debug)]
pub struct PossibilityAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    
    /// The space of possible future strengths (uniform distribution)
    pub possible_futures: Vec<f64>,
    
    /// Entropy of the possibility space
    pub possibility_entropy: f64,
}

impl PossibilityAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let s = rng.gen_range(0.1..0.5);
        
        // Generate uniform possibility space
        let futures: Vec<f64> = (0..10).map(|i| i as f64 / 10.0).collect();
        
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: s,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            possible_futures: futures,
            possibility_entropy: 1.0, // Maximum entropy = uniform
        }
    }
    
    /// Sample from possibilities uniformly (no prediction)
    pub fn sample_future(&self) -> f64 {
        let mut rng = rand::thread_rng();
        let idx = rng.gen_range(0..self.possible_futures.len());
        self.possible_futures[idx]
    }
    
    /// Update possibility space based on current state
    pub fn update_possibilities(&mut self) {
        // Possibilities contract around current state over time
        // But no PREDICTION - just narrowing of what's possible
        let center = self.strength;
        let width = 0.3;
        self.possible_futures = (0..10)
            .map(|i| {
                let v = i as f64 / 10.0;
                if (v - center).abs() < width { v } else { center }
            })
            .collect();
        
        // Entropy decreases as possibilities narrow
        let unique: std::collections::HashSet<u64> = self.possible_futures
            .iter().map(|&x| (x * 1000.0) as u64).collect();
        self.possibility_entropy = unique.len() as f64 / 10.0;
    }
}

/// A relation with constrained possibilities AND prediction
#[derive(Clone, Debug)]
pub struct ConstrainedAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    
    /// Weighted possibilities (not uniform)
    pub possibility_weights: Vec<f64>,
    
    /// Predicted most likely future
    pub prediction: f64,
    
    prev_strength: f64,
}

impl ConstrainedAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let s = rng.gen_range(0.1..0.5);
        
        // Start with uniform weights
        let weights = vec![0.1; 10];
        
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: s,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            possibility_weights: weights,
            prediction: s,
            prev_strength: s,
        }
    }
    
    /// Update weights based on history (learning which futures are likely)
    pub fn update_constraints(&mut self) {
        let momentum = self.strength - self.prev_strength;
        
        // Predict next state
        self.prediction = (self.strength + momentum * 0.5).clamp(0.0, 1.0);
        
        // Update weights: increase weight of possibilities near prediction
        for (i, w) in self.possibility_weights.iter_mut().enumerate() {
            let v = i as f64 / 10.0;
            let dist = (v - self.prediction).abs();
            if dist < 0.2 {
                *w = (*w * 1.1).min(1.0);
            } else {
                *w = (*w * 0.95).max(0.01);
            }
        }
        
        // Normalize
        let sum: f64 = self.possibility_weights.iter().sum();
        if sum > 0.0 {
            for w in &mut self.possibility_weights {
                *w /= sum;
            }
        }
        
        self.prev_strength = self.strength;
    }
    
    /// Sample from weighted possibilities
    pub fn sample_future(&self) -> f64 {
        let mut rng = rand::thread_rng();
        let r: f64 = rng.gen();
        let mut cumsum = 0.0;
        for (i, &w) in self.possibility_weights.iter().enumerate() {
            cumsum += w;
            if r < cumsum {
                return i as f64 / 10.0;
            }
        }
        self.prediction
    }
}

#[derive(Clone)]
pub struct UniverseConfig {
    pub coupling: f64,
    pub decay: f64,
    pub noise: f64,
}

impl Default for UniverseConfig {
    fn default() -> Self {
        Self { coupling: 0.183, decay: 0.0967, noise: 0.0123 }
    }
}

/// Universe with possibilities only (no prediction)
pub struct PossibilitySubstrate {
    atoms: HashMap<u64, PossibilityAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: UniverseConfig,
}

impl PossibilitySubstrate {
    pub fn new(n: usize, prob: f64, config: UniverseConfig) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
        };
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < prob { s.create_atom(i as u64, j as u64); }
            }
        }
        s
    }
    
    fn create_atom(&mut self, a: u64, b: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, PossibilityAtom::new(id, a, b));
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        id
    }
    
    fn neighbors(&self, id: u64) -> Vec<u64> {
        let Some(a) = self.atoms.get(&id) else { return vec![]; };
        let mut n = Vec::new();
        if let Some(v) = self.intersections.get(&a.endpoints.0) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        if let Some(v) = self.intersections.get(&a.endpoints.1) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        n.sort(); n.dedup(); n
    }
    
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();
        
        for a in self.atoms.values_mut() { a.update_possibilities(); }
        
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            
            for nid in self.neighbors(id) {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    
                    // Coupling based on overlap of possibility spaces
                    let overlap = a.possibility_entropy.min(nb.possibility_entropy);
                    ds += c * overlap * 0.01;
                }
            }
            (id, ds, dp)
        }).collect();
        
        for (id, ds, dp) in updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                a.strength = (a.strength + ds).clamp(0.0, 1.0);
                a.phase = (a.phase + dp) % std::f64::consts::TAU;
            }
        }
        
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - self.config.decay * dt;
            a.strength += rng.gen_range(-self.config.noise..self.config.noise);
            a.strength = a.strength.clamp(0.0, 1.0);
        }
        
        let dead: Vec<u64> = self.atoms.iter()
            .filter(|(_, a)| a.strength < 0.001).map(|(&id, _)| id).collect();
        for id in dead {
            if let Some(a) = self.atoms.remove(&id) {
                if let Some(v) = self.intersections.get_mut(&a.endpoints.0) { v.retain(|&x| x != id); }
                if let Some(v) = self.intersections.get_mut(&a.endpoints.1) { v.retain(|&x| x != id); }
            }
        }
    }
    
    pub fn activate_path(&mut self, path: &[u64], s: f64) {
        for w in path.windows(2) {
            let (a, b) = (w[0].min(w[1]), w[0].max(w[1]));
            let aid = self.atoms.iter().find(|(_, at)| at.endpoints == (a, b))
                .map(|(&id, _)| id).unwrap_or_else(|| self.create_atom(a, b));
            if let Some(at) = self.atoms.get_mut(&aid) { at.strength = (at.strength + s).min(1.0); }
        }
    }
    
    pub fn measure(&self) -> (f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0); }
        
        let sync = {
            let (mut sc, mut ss, mut t) = (0.0, 0.0, 0.0);
            for a in self.atoms.values() {
                sc += a.phase.cos() * a.strength;
                ss += a.phase.sin() * a.strength;
                t += a.strength;
            }
            if t < 1e-10 { 0.0 } else { (sc*sc + ss*ss).sqrt() / t }
        };
        
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n as f64;
        let diff = (strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
        
        let corr = {
            let atoms: Vec<&PossibilityAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares {
                        // Correlation based on entropy similarity
                        let sim = 1.0 - (a1.possibility_entropy - a2.possibility_entropy).abs();
                        cors.push(sim);
                    }
                }
            }
            if cors.is_empty() { 0.0 } else { cors.iter().sum::<f64>() / cors.len() as f64 }
        };
        
        let q = {
            let m = (sync + diff + corr) / 3.0;
            let bal = 1.0 - ((sync - m).abs() + (diff - m).abs() + (corr - m).abs()) / 3.0;
            let pres = (sync.min(0.5) + diff.min(0.3) + corr.min(0.5)) / 1.3;
            let mid = self.atoms.values().filter(|a| a.strength > 0.3 && a.strength < 0.7)
                .count() as f64 / n as f64;
            (bal * 0.4 + pres * 0.4 + mid * 0.2).min(1.0)
        };
        
        (sync, diff, corr, q)
    }
}

/// Universe with constrained possibilities + prediction
pub struct ConstrainedSubstrate {
    atoms: HashMap<u64, ConstrainedAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: UniverseConfig,
}

impl ConstrainedSubstrate {
    pub fn new(n: usize, prob: f64, config: UniverseConfig) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
        };
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < prob { s.create_atom(i as u64, j as u64); }
            }
        }
        s
    }
    
    fn create_atom(&mut self, a: u64, b: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, ConstrainedAtom::new(id, a, b));
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        id
    }
    
    fn neighbors(&self, id: u64) -> Vec<u64> {
        let Some(a) = self.atoms.get(&id) else { return vec![]; };
        let mut n = Vec::new();
        if let Some(v) = self.intersections.get(&a.endpoints.0) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        if let Some(v) = self.intersections.get(&a.endpoints.1) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        n.sort(); n.dedup(); n
    }
    
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();
        
        for a in self.atoms.values_mut() { a.update_constraints(); }
        
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            
            for nid in self.neighbors(id) {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    
                    // Coupling based on prediction similarity
                    let pred_diff = (a.prediction - nb.prediction).abs();
                    if pred_diff < 0.2 { ds += c * 0.01; }
                    else { ds -= c * 0.002; }
                }
            }
            (id, ds, dp)
        }).collect();
        
        for (id, ds, dp) in updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                a.strength = (a.strength + ds).clamp(0.0, 1.0);
                a.phase = (a.phase + dp) % std::f64::consts::TAU;
            }
        }
        
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - self.config.decay * dt;
            a.strength += rng.gen_range(-self.config.noise..self.config.noise);
            a.strength = a.strength.clamp(0.0, 1.0);
        }
        
        let dead: Vec<u64> = self.atoms.iter()
            .filter(|(_, a)| a.strength < 0.001).map(|(&id, _)| id).collect();
        for id in dead {
            if let Some(a) = self.atoms.remove(&id) {
                if let Some(v) = self.intersections.get_mut(&a.endpoints.0) { v.retain(|&x| x != id); }
                if let Some(v) = self.intersections.get_mut(&a.endpoints.1) { v.retain(|&x| x != id); }
            }
        }
    }
    
    pub fn activate_path(&mut self, path: &[u64], s: f64) {
        for w in path.windows(2) {
            let (a, b) = (w[0].min(w[1]), w[0].max(w[1]));
            let aid = self.atoms.iter().find(|(_, at)| at.endpoints == (a, b))
                .map(|(&id, _)| id).unwrap_or_else(|| self.create_atom(a, b));
            if let Some(at) = self.atoms.get_mut(&aid) { at.strength = (at.strength + s).min(1.0); }
        }
    }
    
    pub fn measure(&self) -> (f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0); }
        
        let sync = {
            let (mut sc, mut ss, mut t) = (0.0, 0.0, 0.0);
            for a in self.atoms.values() {
                sc += a.phase.cos() * a.strength;
                ss += a.phase.sin() * a.strength;
                t += a.strength;
            }
            if t < 1e-10 { 0.0 } else { (sc*sc + ss*ss).sqrt() / t }
        };
        
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n as f64;
        let diff = (strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n as f64).sqrt();
        
        let corr = {
            let atoms: Vec<&ConstrainedAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares {
                        let sim = 1.0 - (a1.prediction - a2.prediction).abs();
                        cors.push(sim);
                    }
                }
            }
            if cors.is_empty() { 0.0 } else { cors.iter().sum::<f64>() / cors.len() as f64 }
        };
        
        let q = {
            let m = (sync + diff + corr) / 3.0;
            let bal = 1.0 - ((sync - m).abs() + (diff - m).abs() + (corr - m).abs()) / 3.0;
            let pres = (sync.min(0.5) + diff.min(0.3) + corr.min(0.5)) / 1.3;
            let mid = self.atoms.values().filter(|a| a.strength > 0.3 && a.strength < 0.7)
                .count() as f64 / n as f64;
            (bal * 0.4 + pres * 0.4 + mid * 0.2).min(1.0)
        };
        
        (sync, diff, corr, q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_possibility_substrate() {
        let mut s = PossibilitySubstrate::new(20, 0.2, UniverseConfig::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (_, _, _, q) = s.measure();
        assert!(q >= 0.0);
    }
    
    #[test]
    fn test_constrained_substrate() {
        let mut s = ConstrainedSubstrate::new(20, 0.2, UniverseConfig::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (_, _, _, q) = s.measure();
        assert!(q >= 0.0);
    }
}
