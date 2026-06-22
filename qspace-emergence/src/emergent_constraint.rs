//! Experiment 7: Do Constraints Emerge?
//!
//! The critical question: Are constraints fundamental or do they
//! emerge spontaneously from interaction between possibilities?
//!
//! Two universes:
//! A) External Constraints - Rules are programmed from outside
//! B) Emergent Constraints - Constraints arise from relation interactions
//!
//! If B ≈ A or B > A: Constraints EMERGE, they are not fundamental
//! This would mean descending another level toward the conceptual atom

use std::collections::HashMap;
use rand::Rng;

/// Relation with NO built-in constraints
/// Constraints must emerge from interactions
#[derive(Clone, Debug)]
pub struct PotentialAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    
    /// Raw potential (unconstrained possibility space)
    pub potential: f64,
    
    /// Emergent constraint (starts at 0, builds from interactions)
    pub emergent_constraint: f64,
}

impl PotentialAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: rng.gen_range(0.1..0.5),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            potential: 1.0, // Maximum potential
            emergent_constraint: 0.0, // No constraint initially
        }
    }
}

/// Relation with EXTERNAL (programmed) constraints
#[derive(Clone, Debug)]
pub struct ConstrainedAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    pub potential: f64,
    
    /// External constraint (programmed rule)
    pub external_constraint: f64,
    
    prev_strength: f64,
}

impl ConstrainedAtom {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        let s = rng.gen_range(0.1..0.5);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: s,
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            frequency: rng.gen_range(0.5..2.0),
            potential: 1.0,
            external_constraint: 0.5, // Fixed external constraint
            prev_strength: s,
        }
    }
    
    pub fn update_constraint(&mut self) {
        // External rule: constraint based on momentum
        let momentum = (self.strength - self.prev_strength).abs();
        self.external_constraint = (0.5 + momentum * 2.0).min(1.0);
        self.prev_strength = self.strength;
    }
}

#[derive(Clone)]
pub struct Config {
    pub coupling: f64,
    pub decay: f64,
    pub noise: f64,
}

impl Default for Config {
    fn default() -> Self {
        Self { coupling: 0.183, decay: 0.0967, noise: 0.0123 }
    }
}

/// Universe where constraints EMERGE from interactions
pub struct EmergentSubstrate {
    atoms: HashMap<u64, PotentialAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: Config,
}

impl EmergentSubstrate {
    pub fn new(n: usize, prob: f64, config: Config) -> Self {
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
        self.atoms.insert(id, PotentialAtom::new(id, a, b));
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
        
        // KEY: Constraints emerge from neighbor interactions
        let constraint_updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            
            // Constraint emerges from DISAGREEMENT with neighbors
            let mut total_disagreement = 0.0;
            let mut count = 0;
            
            for nid in &neighbors {
                if let Some(nb) = self.atoms.get(nid) {
                    // Disagreement in strength
                    let s_diff = (a.strength - nb.strength).abs();
                    // Disagreement in phase
                    let p_diff = ((a.phase - nb.phase).abs() % std::f64::consts::PI) 
                        / std::f64::consts::PI;
                    
                    total_disagreement += s_diff + p_diff;
                    count += 1;
                }
            }
            
            let avg_disagreement = if count > 0 { 
                total_disagreement / count as f64 
            } else { 0.0 };
            
            // Emergent constraint: high disagreement = high constraint
            // This is SELF-ORGANIZATION, not external rule
            (id, avg_disagreement)
        }).collect();
        
        for (id, constraint) in constraint_updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                // Smooth update of emergent constraint
                a.emergent_constraint = a.emergent_constraint * 0.9 + constraint * 0.1;
            }
        }
        
        // Dynamics influenced by emergent constraints
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    
                    // Coupling modulated by EMERGENT constraints
                    let constraint_factor = 1.0 - (a.emergent_constraint + nb.emergent_constraint) / 2.0;
                    
                    if a.emergent_constraint > 0.3 && nb.emergent_constraint > 0.3 {
                        // Both constrained: differentiate
                        ds -= c * 0.005 * constraint_factor;
                    } else {
                        // Low constraint: can couple
                        ds += c * 0.01 * constraint_factor;
                    }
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
    
    pub fn measure(&self) -> (f64, f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0, 0.0); }
        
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
        
        // Average emergent constraint
        let avg_constraint = self.atoms.values()
            .map(|a| a.emergent_constraint).sum::<f64>() / n as f64;
        
        let corr = {
            let atoms: Vec<&PotentialAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares {
                        // Correlation based on constraint similarity
                        let sim = 1.0 - (a1.emergent_constraint - a2.emergent_constraint).abs();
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
        
        (sync, diff, corr, q, avg_constraint)
    }
}

/// Universe with EXTERNAL (programmed) constraints
pub struct ExternalSubstrate {
    atoms: HashMap<u64, ConstrainedAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: Config,
}

impl ExternalSubstrate {
    pub fn new(n: usize, prob: f64, config: Config) -> Self {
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
        
        // External constraint update (programmed rule)
        for a in self.atoms.values_mut() { a.update_constraint(); }
        
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.coupling * a.strength * nb.strength;
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    
                    // Coupling modulated by EXTERNAL constraints
                    let constraint_factor = 1.0 - (a.external_constraint + nb.external_constraint) / 2.0;
                    
                    if a.external_constraint > 0.5 && nb.external_constraint > 0.5 {
                        ds -= c * 0.005 * constraint_factor;
                    } else {
                        ds += c * 0.01 * constraint_factor;
                    }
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
    
    pub fn measure(&self) -> (f64, f64, f64, f64, f64) {
        let n = self.atoms.len();
        if n == 0 { return (0.0, 0.0, 0.0, 0.0, 0.0); }
        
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
        
        let avg_constraint = self.atoms.values()
            .map(|a| a.external_constraint).sum::<f64>() / n as f64;
        
        let corr = {
            let atoms: Vec<&ConstrainedAtom> = self.atoms.values().collect();
            let mut cors = Vec::new();
            for (i, a1) in atoms.iter().enumerate() {
                for a2 in atoms.iter().skip(i + 1) {
                    let shares = a1.endpoints.0 == a2.endpoints.0 || a1.endpoints.0 == a2.endpoints.1
                        || a1.endpoints.1 == a2.endpoints.0 || a1.endpoints.1 == a2.endpoints.1;
                    if !shares {
                        let sim = 1.0 - (a1.external_constraint - a2.external_constraint).abs();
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
        
        (sync, diff, corr, q, avg_constraint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_emergent_substrate() {
        let mut s = EmergentSubstrate::new(20, 0.2, Config::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (_, _, _, q, c) = s.measure();
        assert!(q >= 0.0 && c >= 0.0);
    }
    
    #[test]
    fn test_external_substrate() {
        let mut s = ExternalSubstrate::new(20, 0.2, Config::default());
        for _ in 0..50 { s.evolve(0.01); }
        let (_, _, _, q, c) = s.measure();
        assert!(q >= 0.0 && c >= 0.0);
    }
}
