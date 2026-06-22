//! Experiment 5: Isolating Prediction vs Memory
//!
//! Three universes:
//! A) Pure Relation - No memory, no expectation
//! B) Memory Only - Memory without expectation  
//! C) Prediction Only - Expectation without memory history
//!
//! If Universe C wins, then: Prediction > Memory

use std::collections::HashMap;
use rand::Rng;

/// Universe A: Pure relation (no memory, no expectation)
#[derive(Clone, Debug)]
pub struct PureAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
}

impl PureAtom {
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

/// Universe B: Memory only (accumulated history, no prediction)
#[derive(Clone, Debug)]
pub struct MemoryOnlyAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    pub accumulated: f64,
    pub momentum: f64,
    pub variance: f64,
    prev_strength: f64,
}

impl MemoryOnlyAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let s = rng.gen_range(0.1..0.5);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: s,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            accumulated: s,
            momentum: 0.0,
            variance: 0.0,
            prev_strength: s,
        }
    }
    
    pub fn update_memory(&mut self) {
        let alpha = 0.1;
        self.accumulated = self.accumulated * (1.0 - alpha) + self.strength * alpha;
        self.momentum = self.momentum * 0.9 + (self.strength - self.prev_strength) * 0.1;
        let delta = self.strength - self.accumulated;
        self.variance = self.variance * 0.95 + delta * delta * 0.05;
        self.prev_strength = self.strength;
    }
    
    pub fn persistence(&self) -> f64 {
        1.0 / (1.0 + self.variance.sqrt() * 10.0)
    }
}

/// Universe C: Prediction only (expectation without history storage)
#[derive(Clone, Debug)]
pub struct PredictiveAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    pub expectation: f64,
    prev_strength: f64,
}

impl PredictiveAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let s = rng.gen_range(0.1..0.5);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: s,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            expectation: s,
            prev_strength: s,
        }
    }
    
    pub fn update_expectation(&mut self) {
        let momentum = self.strength - self.prev_strength;
        self.expectation = (self.strength + momentum * 0.5).clamp(0.0, 1.0);
        self.prev_strength = self.strength;
    }
}

#[derive(Clone, Debug)]
pub struct UniverseConfig {
    pub resonance_coupling: f64,
    pub decay_rate: f64,
    pub noise: f64,
}

impl Default for UniverseConfig {
    fn default() -> Self {
        Self {
            resonance_coupling: 0.183,
            decay_rate: 0.0967,
            noise: 0.0123,
        }
    }
}

/// Universe A: Pure relations substrate
pub struct PureSubstrate {
    atoms: HashMap<u64, PureAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: UniverseConfig,
}

impl PureSubstrate {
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
        self.atoms.insert(id, PureAtom::new(id, a, b));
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
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            for nid in self.neighbors(id) {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.resonance_coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    ds += c * 0.005;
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
            a.strength *= 1.0 - self.config.decay_rate * dt;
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
            let atoms: Vec<&PureAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares { cors.push(1.0 - (a1.strength - a2.strength).abs()); }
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

/// Universe B: Memory Only substrate
pub struct MemoryOnlySubstrate {
    atoms: HashMap<u64, MemoryOnlyAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: UniverseConfig,
}

impl MemoryOnlySubstrate {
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
        self.atoms.insert(id, MemoryOnlyAtom::new(id, a, b));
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
        
        for a in self.atoms.values_mut() { a.update_memory(); }
        
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            for nid in self.neighbors(id) {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.resonance_coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    ds += c * 0.005;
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
            let eff_decay = self.config.decay_rate * (1.0 - a.persistence() * 0.9);
            a.strength *= 1.0 - eff_decay * dt;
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
            let atoms: Vec<&MemoryOnlyAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares {
                        let d = (a1.accumulated - a2.accumulated).abs()
                            + (a1.momentum - a2.momentum).abs();
                        cors.push(1.0 / (1.0 + d));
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

/// Universe C: Prediction Only substrate (THE KEY TEST)
pub struct PredictiveSubstrate {
    atoms: HashMap<u64, PredictiveAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: UniverseConfig,
}

impl PredictiveSubstrate {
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
        self.atoms.insert(id, PredictiveAtom::new(id, a, b));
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
        for a in self.atoms.values_mut() { a.update_expectation(); }
        
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            for nid in self.neighbors(id) {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.resonance_coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    let exp_diff = (a.expectation - nb.expectation).abs();
                    if exp_diff < 0.2 { ds += c * 0.01; }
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
            a.strength *= 1.0 - self.config.decay_rate * dt;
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
            let atoms: Vec<&PredictiveAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares { cors.push(1.0 - (a1.expectation - a2.expectation).abs()); }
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
    fn test_pure_substrate() {
        let mut s = PureSubstrate::new(20, 0.2, UniverseConfig::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (sync, _, _, q) = s.measure();
        assert!(sync >= 0.0 && q >= 0.0);
    }
    #[test]
    fn test_memory_only_substrate() {
        let mut s = MemoryOnlySubstrate::new(20, 0.2, UniverseConfig::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (sync, _, _, q) = s.measure();
        assert!(sync >= 0.0 && q >= 0.0);
    }
    #[test]
    fn test_predictive_substrate() {
        let mut s = PredictiveSubstrate::new(20, 0.2, UniverseConfig::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (sync, _, _, q) = s.measure();
        assert!(sync >= 0.0 && q >= 0.0);
    }
}
