//! Experiment 8: Spontaneous Symmetry Breaking
//!
//! The deepest question yet: Can differentiation self-amplify?
//!
//! Two universes:
//! A) Uniform - All potentials identical, no initial differences
//! B) Minimal Noise - One microscopic perturbation (0.0001)
//!
//! If B develops rich structure from almost nothing,
//! we're observing spontaneous symmetry breaking.
//!
//! The fundamental ingredient might be simply:
//! "The capacity to generate differences"

use std::collections::HashMap;
use rand::Rng;

/// Atom with controllable initial uniformity
#[derive(Clone, Debug)]
pub struct SymmetryAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub frequency: f64,
    pub potential: f64,
}

impl SymmetryAtom {
    /// Create with UNIFORM initial state
    pub fn uniform(id: u64, a: u64, b: u64) -> Self {
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: 0.5,      // Exactly the same
            phase: 0.0,         // Exactly the same
            frequency: 1.0,     // Exactly the same
            potential: 1.0,     // Exactly the same
        }
    }
    
    /// Create with MICROSCOPIC perturbation
    pub fn perturbed(id: u64, a: u64, b: u64, perturbation: f64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: 0.5 + rng.gen_range(-perturbation..perturbation),
            phase: rng.gen_range(-perturbation..perturbation),
            frequency: 1.0 + rng.gen_range(-perturbation..perturbation),
            potential: 1.0,
        }
    }
}

#[derive(Clone)]
pub struct SymmetryConfig {
    pub coupling: f64,
    pub decay: f64,
    pub noise: f64,  // Can be zero for pure test
}

impl Default for SymmetryConfig {
    fn default() -> Self {
        Self { 
            coupling: 0.183, 
            decay: 0.01,  // Lower decay to let structure develop
            noise: 0.0,   // NO external noise - pure test
        }
    }
}

pub struct SymmetrySubstrate {
    atoms: HashMap<u64, SymmetryAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    config: SymmetryConfig,
    uniform: bool,
    perturbation: f64,
}

impl SymmetrySubstrate {
    pub fn new_uniform(n: usize, prob: f64, config: SymmetryConfig) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
            uniform: true,
            perturbation: 0.0,
        };
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < prob { 
                    s.create_atom_uniform(i as u64, j as u64); 
                }
            }
        }
        s
    }
    
    pub fn new_perturbed(n: usize, prob: f64, config: SymmetryConfig, perturbation: f64) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            config,
            uniform: false,
            perturbation,
        };
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < prob { 
                    s.create_atom_perturbed(i as u64, j as u64, perturbation); 
                }
            }
        }
        s
    }
    
    fn create_atom_uniform(&mut self, a: u64, b: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, SymmetryAtom::uniform(id, a, b));
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
        id
    }
    
    fn create_atom_perturbed(&mut self, a: u64, b: u64, p: f64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, SymmetryAtom::perturbed(id, a, b, p));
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
        
        // Compute local differences (the seed of everything)
        let diff_updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            
            let mut total_diff = 0.0;
            let mut count = 0;
            
            for nid in &neighbors {
                if let Some(nb) = self.atoms.get(nid) {
                    // Difference in strength
                    let s_diff = (a.strength - nb.strength).abs();
                    // Difference in phase
                    let p_diff = (a.phase - nb.phase).abs();
                    
                    total_diff += s_diff + p_diff * 0.1;
                    count += 1;
                }
            }
            
            let local_diff = if count > 0 { total_diff / count as f64 } else { 0.0 };
            (id, local_diff)
        }).collect();
        
        // Dynamics: differences AMPLIFY through interaction
        let updates: Vec<(u64, f64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut dp = a.frequency * dt;
            let mut ds = 0.0;
            
            // Find this atom's local difference
            let my_diff = diff_updates.iter()
                .find(|(i, _)| *i == id)
                .map(|(_, d)| *d)
                .unwrap_or(0.0);
            
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    let c = self.config.coupling * a.strength * nb.strength;
                    
                    // Phase coupling (Kuramoto-like)
                    dp += c * (nb.phase - a.phase).sin() * dt;
                    
                    // KEY: Differences amplify differences
                    // If I'm different from my neighbors, become MORE different
                    if my_diff > 0.01 {
                        // Amplification: push away from neighbor
                        let direction = if a.strength > nb.strength { 1.0 } else { -1.0 };
                        ds += direction * my_diff * c * 0.1;
                    } else {
                        // No difference: slight attraction
                        ds += (nb.strength - a.strength) * c * 0.01;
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
        
        // Minimal decay
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - self.config.decay * dt;
            
            // Only add noise if configured
            if self.config.noise > 0.0 {
                a.strength += rng.gen_range(-self.config.noise..self.config.noise);
            }
            a.strength = a.strength.clamp(0.001, 1.0);
        }
    }
    
    pub fn measure(&self) -> SymmetryMetrics {
        let n = self.atoms.len();
        if n == 0 { 
            return SymmetryMetrics::default(); 
        }
        
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let phases: Vec<f64> = self.atoms.values().map(|a| a.phase).collect();
        
        // Mean and variance of strengths
        let mean_s = strengths.iter().sum::<f64>() / n as f64;
        let var_s = strengths.iter().map(|s| (s - mean_s).powi(2)).sum::<f64>() / n as f64;
        let std_s = var_s.sqrt();
        
        // Phase coherence
        let (sum_cos, sum_sin): (f64, f64) = phases.iter()
            .map(|&p| (p.cos(), p.sin()))
            .fold((0.0, 0.0), |(c, s), (pc, ps)| (c + pc, s + ps));
        let phase_coherence = (sum_cos.powi(2) + sum_sin.powi(2)).sqrt() / n as f64;
        
        // Differentiation index (how spread out are the values?)
        let min_s = strengths.iter().cloned().fold(f64::INFINITY, f64::min);
        let max_s = strengths.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let spread = max_s - min_s;
        
        // Clustering: are there distinct groups?
        let above_mean = strengths.iter().filter(|&&s| s > mean_s).count();
        let below_mean = n - above_mean;
        let cluster_balance = 1.0 - ((above_mean as f64 - below_mean as f64).abs() / n as f64);
        
        // Symmetry breaking index
        // High when: spread is large AND clusters are balanced
        let symmetry_breaking = spread * cluster_balance;
        
        // Quantum-like score
        let sync = phase_coherence;
        let diff = std_s;
        let m = (sync + diff + cluster_balance) / 3.0;
        let balance = 1.0 - ((sync - m).abs() + (diff - m).abs() + (cluster_balance - m).abs()) / 3.0;
        let quantum_score = (balance * 0.5 + symmetry_breaking * 0.5).min(1.0);
        
        SymmetryMetrics {
            mean_strength: mean_s,
            std_strength: std_s,
            spread,
            phase_coherence,
            cluster_balance,
            symmetry_breaking,
            quantum_score,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SymmetryMetrics {
    pub mean_strength: f64,
    pub std_strength: f64,
    pub spread: f64,
    pub phase_coherence: f64,
    pub cluster_balance: f64,
    pub symmetry_breaking: f64,
    pub quantum_score: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_uniform_substrate() {
        let s = SymmetrySubstrate::new_uniform(20, 0.3, SymmetryConfig::default());
        let m = s.measure();
        // Uniform should have very low spread initially
        assert!(m.spread < 0.01);
    }
    
    #[test]
    fn test_perturbed_substrate() {
        let s = SymmetrySubstrate::new_perturbed(20, 0.3, SymmetryConfig::default(), 0.001);
        let m = s.measure();
        // Should have tiny initial spread
        assert!(m.spread < 0.01);
    }
}
