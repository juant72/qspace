//! The Complete Emergence Chain
//!
//! Refined chain based on experimental observations:
//!
//! ```text
//! Relación (con Historia)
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
//! Key insight: The "conceptual atom" is not just a relation,
//! but a **relation that preserves memory of previous interactions**.
//!
//! Without history → no persistence
//! Without persistence → no differentiation  
//! Without differentiation → no information
//! Without information → nothing can evolve toward complex structure

use std::collections::HashMap;
use rand::Rng;

/// The conceptual atom: A relation with memory
#[derive(Clone, Debug)]
pub struct MemoryRelation {
    pub id: u64,
    pub endpoints: (u64, u64),
    
    // Current state
    pub strength: f64,
    pub phase: f64,
    
    // HISTORY - the key ingredient
    pub history: Vec<f64>,
    pub history_capacity: usize,
    
    // Derived from history
    pub persistence: f64,      // How stable over time
    pub trend: f64,            // Strengthening or weakening
    pub volatility: f64,       // How much it fluctuates
    
    // Resonance properties
    pub natural_freq: f64,
    
    // Correlation tracking
    pub correlation_partners: Vec<(u64, f64)>,  // (relation_id, correlation)
}

impl MemoryRelation {
    pub fn new(id: u64, a: u64, b: u64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: rng.gen_range(0.1..0.5),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            history: Vec::with_capacity(100),
            history_capacity: 100,
            persistence: 0.5,
            trend: 0.0,
            volatility: 0.0,
            natural_freq: rng.gen_range(0.5..2.0),
            correlation_partners: Vec::new(),
        }
    }
    
    /// Record current state to history and update derived metrics
    pub fn record(&mut self) {
        self.history.push(self.strength);
        if self.history.len() > self.history_capacity {
            self.history.remove(0);
        }
        
        // Update derived metrics from history
        self.update_persistence();
        self.update_trend();
        self.update_volatility();
    }
    
    fn update_persistence(&mut self) {
        if self.history.len() < 10 {
            return;
        }
        
        // Persistence = how stable the strength has been
        let recent: Vec<f64> = self.history.iter().rev().take(20).copied().collect();
        let mean: f64 = recent.iter().sum::<f64>() / recent.len() as f64;
        let variance: f64 = recent.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / recent.len() as f64;
        
        // Low variance = high persistence
        self.persistence = 1.0 / (1.0 + variance.sqrt() * 10.0);
    }
    
    fn update_trend(&mut self) {
        if self.history.len() < 10 {
            return;
        }
        
        let recent: Vec<f64> = self.history.iter().rev().take(10).copied().collect();
        let older: Vec<f64> = self.history.iter().rev().skip(10).take(10).copied().collect();
        
        if older.is_empty() {
            return;
        }
        
        let recent_mean: f64 = recent.iter().sum::<f64>() / recent.len() as f64;
        let older_mean: f64 = older.iter().sum::<f64>() / older.len() as f64;
        
        self.trend = recent_mean - older_mean;
    }
    
    fn update_volatility(&mut self) {
        if self.history.len() < 5 {
            return;
        }
        
        // Volatility = average absolute change between consecutive values
        let changes: Vec<f64> = self.history.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .collect();
        
        self.volatility = changes.iter().sum::<f64>() / changes.len() as f64;
    }
    
    /// Check if this relation has "memory" (history affects current behavior)
    pub fn has_memory(&self) -> bool {
        self.history.len() >= 10 && self.persistence > 0.3
    }
}

/// Metrics for the complete emergence chain
#[derive(Clone, Debug, Default)]
pub struct EmergenceChainMetrics {
    // Level 1: Relations with History
    pub n_relations: usize,
    pub n_with_memory: usize,
    pub avg_history_length: f64,
    
    // Level 2: Resonance
    pub sync_order: f64,
    pub n_sync_clusters: usize,
    
    // Level 3: Persistence
    pub avg_persistence: f64,
    pub n_persistent: usize,
    
    // Level 4: Differentiation
    pub differentiation: f64,
    pub strength_variance: f64,
    
    // Level 5: Information
    pub information_bits: f64,
    pub structural_entropy: f64,
    
    // Level 6: Correlation
    pub avg_correlation: f64,
    pub n_correlated_pairs: usize,
    pub long_range_correlation: f64,
    
    // Level 7: Coherence
    pub coherence: f64,
    pub coherent_fraction: f64,
    
    // Level 8: Quantum-like
    pub quantum_score: f64,
    pub superposition_index: f64,
    pub interference_visibility: f64,
}

/// The complete emergence substrate
pub struct EmergenceChain {
    relations: HashMap<u64, MemoryRelation>,
    intersection_relations: HashMap<u64, Vec<u64>>,
    next_id: u64,
    time: f64,
    config: ChainConfig,
}

#[derive(Clone, Debug)]
pub struct ChainConfig {
    pub resonance_coupling: f64,
    pub decay_rate: f64,
    pub noise: f64,
    pub correlation_threshold: f64,
    pub coherence_threshold: f64,
}

impl Default for ChainConfig {
    fn default() -> Self {
        Self {
            resonance_coupling: 0.1,
            decay_rate: 0.01,
            noise: 0.02,
            correlation_threshold: 0.5,
            coherence_threshold: 0.7,
        }
    }
}

impl EmergenceChain {
    pub fn new(n_intersections: usize, connection_prob: f64) -> Self {
        let mut chain = Self {
            relations: HashMap::new(),
            intersection_relations: HashMap::new(),
            next_id: 0,
            time: 0.0,
            config: ChainConfig::default(),
        };
        
        // Initialize intersections
        for i in 0..n_intersections {
            chain.intersection_relations.insert(i as u64, Vec::new());
        }
        
        // Create initial relations
        let mut rng = rand::thread_rng();
        for i in 0..n_intersections {
            for j in (i+1)..n_intersections {
                if rng.gen::<f64>() < connection_prob {
                    chain.create_relation(i as u64, j as u64);
                }
            }
        }
        
        chain
    }
    
    pub fn create_relation(&mut self, a: u64, b: u64) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        
        let relation = MemoryRelation::new(id, a, b);
        self.relations.insert(id, relation);
        
        self.intersection_relations.entry(a).or_default().push(id);
        self.intersection_relations.entry(b).or_default().push(id);
        
        id
    }
    
    /// Single evolution step through the complete chain
    pub fn evolve(&mut self, dt: f64) {
        let mut rng = rand::thread_rng();
        
        // === LEVEL 1: Relations with History ===
        // Record history for all relations
        for rel in self.relations.values_mut() {
            rel.record();
        }
        
        // === LEVEL 2: Resonance ===
        let resonance_updates = self.compute_resonance(dt);
        for (id, delta_strength, delta_phase) in resonance_updates {
            if let Some(rel) = self.relations.get_mut(&id) {
                rel.strength = (rel.strength + delta_strength).clamp(0.0, 1.0);
                rel.phase = (rel.phase + delta_phase) % std::f64::consts::TAU;
            }
        }
        
        // === LEVEL 3: Persistence ===
        // Natural decay (persistent relations decay slower)
        for rel in self.relations.values_mut() {
            let effective_decay = self.config.decay_rate * (1.0 - rel.persistence * 0.9);
            rel.strength *= 1.0 - effective_decay * dt;
        }
        
        // === LEVEL 4: Differentiation ===
        // Add structured noise that maintains differentiation
        for rel in self.relations.values_mut() {
            // Noise proportional to volatility (volatile relations get more noise)
            let noise_scale = self.config.noise * (1.0 + rel.volatility);
            rel.strength += rng.gen_range(-noise_scale..noise_scale);
            rel.strength = rel.strength.clamp(0.0, 1.0);
        }
        
        // === LEVEL 5-6: Information & Correlation ===
        self.update_correlations();
        
        // === LEVEL 7: Coherence ===
        // Coherent relations reinforce each other
        self.apply_coherence_dynamics(dt);
        
        // Prune dead relations
        self.prune_dead();
        
        self.time += dt;
    }
    
    fn compute_resonance(&self, dt: f64) -> Vec<(u64, f64, f64)> {
        let mut updates = Vec::new();
        
        for (&id, rel) in &self.relations {
            let neighbors = self.get_neighbors(id);
            let mut delta_phase = rel.natural_freq * dt;
            let mut delta_strength = 0.0;
            
            for neighbor_id in neighbors {
                if let Some(neighbor) = self.relations.get(&neighbor_id) {
                    let phase_diff = neighbor.phase - rel.phase;
                    let coupling = self.config.resonance_coupling 
                        * rel.strength * neighbor.strength;
                    
                    // Kuramoto coupling
                    delta_phase += coupling * phase_diff.sin() * dt;
                    
                    // In-phase relations strengthen each other
                    if phase_diff.abs() < std::f64::consts::PI / 4.0 {
                        delta_strength += coupling * 0.01;
                    }
                }
            }
            
            updates.push((id, delta_strength, delta_phase));
        }
        
        updates
    }
    
    fn get_neighbors(&self, rel_id: u64) -> Vec<u64> {
        let Some(rel) = self.relations.get(&rel_id) else {
            return Vec::new();
        };
        
        let (a, b) = rel.endpoints;
        let mut neighbors = Vec::new();
        
        if let Some(ids) = self.intersection_relations.get(&a) {
            neighbors.extend(ids.iter().filter(|&&id| id != rel_id));
        }
        if let Some(ids) = self.intersection_relations.get(&b) {
            neighbors.extend(ids.iter().filter(|&&id| id != rel_id));
        }
        
        neighbors.sort();
        neighbors.dedup();
        neighbors
    }
    
    fn update_correlations(&mut self) {
        let ids: Vec<u64> = self.relations.keys().copied().collect();
        
        // Compute pairwise correlations based on history
        let mut correlations: HashMap<(u64, u64), f64> = HashMap::new();
        
        for (i, &id1) in ids.iter().enumerate() {
            for &id2 in ids.iter().skip(i + 1) {
                if let (Some(r1), Some(r2)) = (self.relations.get(&id1), self.relations.get(&id2)) {
                    let corr = self.compute_correlation(&r1.history, &r2.history);
                    if corr.abs() > self.config.correlation_threshold {
                        correlations.insert((id1, id2), corr);
                    }
                }
            }
        }
        
        // Update correlation partners
        for rel in self.relations.values_mut() {
            rel.correlation_partners.clear();
        }
        
        for ((id1, id2), corr) in correlations {
            if let Some(r1) = self.relations.get_mut(&id1) {
                r1.correlation_partners.push((id2, corr));
            }
            if let Some(r2) = self.relations.get_mut(&id2) {
                r2.correlation_partners.push((id1, corr));
            }
        }
    }
    
    fn compute_correlation(&self, h1: &[f64], h2: &[f64]) -> f64 {
        let n = h1.len().min(h2.len());
        if n < 10 {
            return 0.0;
        }
        
        let h1: Vec<f64> = h1.iter().rev().take(n).copied().collect();
        let h2: Vec<f64> = h2.iter().rev().take(n).copied().collect();
        
        let mean1: f64 = h1.iter().sum::<f64>() / n as f64;
        let mean2: f64 = h2.iter().sum::<f64>() / n as f64;
        
        let mut cov = 0.0;
        let mut var1 = 0.0;
        let mut var2 = 0.0;
        
        for i in 0..n {
            let d1 = h1[i] - mean1;
            let d2 = h2[i] - mean2;
            cov += d1 * d2;
            var1 += d1 * d1;
            var2 += d2 * d2;
        }
        
        let denom = (var1 * var2).sqrt();
        if denom < 1e-10 {
            return 0.0;
        }
        
        cov / denom
    }
    
    fn apply_coherence_dynamics(&mut self, dt: f64) {
        // Collect coherent groups (relations with high mutual correlation)
        let mut coherent_boost: HashMap<u64, f64> = HashMap::new();
        
        for (&id, rel) in &self.relations {
            let n_coherent = rel.correlation_partners.iter()
                .filter(|(_, c)| *c > self.config.coherence_threshold)
                .count();
            
            if n_coherent >= 2 {
                // This relation is part of a coherent group
                coherent_boost.insert(id, 0.01 * n_coherent as f64);
            }
        }
        
        // Apply coherence boost
        for (id, boost) in coherent_boost {
            if let Some(rel) = self.relations.get_mut(&id) {
                rel.strength = (rel.strength + boost * dt).min(1.0);
            }
        }
    }
    
    fn prune_dead(&mut self) {
        let dead: Vec<u64> = self.relations.iter()
            .filter(|(_, r)| r.strength < 0.001)
            .map(|(&id, _)| id)
            .collect();
        
        for id in dead {
            if let Some(rel) = self.relations.remove(&id) {
                let (a, b) = rel.endpoints;
                if let Some(v) = self.intersection_relations.get_mut(&a) {
                    v.retain(|&x| x != id);
                }
                if let Some(v) = self.intersection_relations.get_mut(&b) {
                    v.retain(|&x| x != id);
                }
            }
        }
    }
    
    /// Compute metrics for the complete emergence chain
    pub fn metrics(&self) -> EmergenceChainMetrics {
        let n = self.relations.len();
        if n == 0 {
            return EmergenceChainMetrics::default();
        }
        
        // Level 1: Relations with History
        let n_with_memory = self.relations.values().filter(|r| r.has_memory()).count();
        let avg_history = self.relations.values()
            .map(|r| r.history.len() as f64)
            .sum::<f64>() / n as f64;
        
        // Level 2: Resonance (sync order)
        let (sync_order, _) = self.sync_order_parameter();
        let n_sync_clusters = self.count_sync_clusters();
        
        // Level 3: Persistence
        let avg_persistence = self.relations.values()
            .map(|r| r.persistence)
            .sum::<f64>() / n as f64;
        let n_persistent = self.relations.values()
            .filter(|r| r.persistence > 0.5)
            .count();
        
        // Level 4: Differentiation
        let strengths: Vec<f64> = self.relations.values().map(|r| r.strength).collect();
        let mean_strength = strengths.iter().sum::<f64>() / n as f64;
        let variance = strengths.iter()
            .map(|s| (s - mean_strength).powi(2))
            .sum::<f64>() / n as f64;
        let differentiation = variance.sqrt();
        
        // Level 5: Information
        let information_bits = self.compute_information();
        let structural_entropy = self.compute_entropy();
        
        // Level 6: Correlation
        let total_correlations: usize = self.relations.values()
            .map(|r| r.correlation_partners.len())
            .sum();
        let n_correlated_pairs = total_correlations / 2;
        let avg_correlation = if n_correlated_pairs > 0 {
            self.relations.values()
                .flat_map(|r| r.correlation_partners.iter().map(|(_, c)| c.abs()))
                .sum::<f64>() / (total_correlations as f64)
        } else {
            0.0
        };
        let long_range_correlation = self.compute_long_range_correlation();
        
        // Level 7: Coherence
        let coherent_count = self.relations.values()
            .filter(|r| {
                r.correlation_partners.iter()
                    .filter(|(_, c)| *c > self.config.coherence_threshold)
                    .count() >= 2
            })
            .count();
        let coherent_fraction = coherent_count as f64 / n as f64;
        let coherence = avg_correlation * coherent_fraction;
        
        // Level 8: Quantum-like
        let superposition_index = self.compute_superposition_index();
        let interference_visibility = self.compute_interference();
        let quantum_score = (superposition_index + interference_visibility + coherence) / 3.0;
        
        EmergenceChainMetrics {
            n_relations: n,
            n_with_memory,
            avg_history_length: avg_history,
            sync_order,
            n_sync_clusters,
            avg_persistence,
            n_persistent,
            differentiation,
            strength_variance: variance,
            information_bits,
            structural_entropy,
            avg_correlation,
            n_correlated_pairs,
            long_range_correlation,
            coherence,
            coherent_fraction,
            quantum_score,
            superposition_index,
            interference_visibility,
        }
    }
    
    fn sync_order_parameter(&self) -> (f64, f64) {
        if self.relations.is_empty() {
            return (0.0, 0.0);
        }
        
        let mut sum_cos = 0.0;
        let mut sum_sin = 0.0;
        let mut total_weight = 0.0;
        
        for rel in self.relations.values() {
            sum_cos += rel.phase.cos() * rel.strength;
            sum_sin += rel.phase.sin() * rel.strength;
            total_weight += rel.strength;
        }
        
        if total_weight < 1e-10 {
            return (0.0, 0.0);
        }
        
        let r = (sum_cos.powi(2) + sum_sin.powi(2)).sqrt() / total_weight;
        let psi = sum_sin.atan2(sum_cos);
        
        (r, psi)
    }
    
    fn count_sync_clusters(&self) -> usize {
        // Count groups of relations with similar phases
        let mut clusters = 0;
        let phase_bins = 8;
        let mut bin_counts = vec![0usize; phase_bins];
        
        for rel in self.relations.values() {
            if rel.strength > 0.3 {
                let bin = ((rel.phase / std::f64::consts::TAU) * phase_bins as f64) as usize;
                let bin = bin.min(phase_bins - 1);
                bin_counts[bin] += 1;
            }
        }
        
        for count in bin_counts {
            if count >= 3 {
                clusters += 1;
            }
        }
        
        clusters
    }
    
    fn compute_information(&self) -> f64 {
        // Information based on differentiation and persistence
        let n = self.relations.len() as f64;
        if n < 2.0 {
            return 0.0;
        }
        
        let strengths: Vec<f64> = self.relations.values().map(|r| r.strength).collect();
        let mean = strengths.iter().sum::<f64>() / n;
        let variance = strengths.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / n;
        
        // Information = log of distinguishable states
        if variance > 0.0 {
            (n * variance).log2().max(0.0)
        } else {
            0.0
        }
    }
    
    fn compute_entropy(&self) -> f64 {
        // Shannon entropy of strength distribution
        let n_bins = 10;
        let mut bins = vec![0usize; n_bins];
        
        for rel in self.relations.values() {
            let bin = ((rel.strength * n_bins as f64) as usize).min(n_bins - 1);
            bins[bin] += 1;
        }
        
        let n = self.relations.len() as f64;
        let mut entropy = 0.0;
        
        for count in bins {
            if count > 0 {
                let p = count as f64 / n;
                entropy -= p * p.ln();
            }
        }
        
        entropy
    }
    
    fn compute_long_range_correlation(&self) -> f64 {
        // Correlation between relations that don't share intersections
        let mut long_range_corrs = Vec::new();
        
        for rel in self.relations.values() {
            for (partner_id, corr) in &rel.correlation_partners {
                if let Some(partner) = self.relations.get(partner_id) {
                    // Check if they share an intersection
                    let shares = rel.endpoints.0 == partner.endpoints.0
                        || rel.endpoints.0 == partner.endpoints.1
                        || rel.endpoints.1 == partner.endpoints.0
                        || rel.endpoints.1 == partner.endpoints.1;
                    
                    if !shares {
                        long_range_corrs.push(corr.abs());
                    }
                }
            }
        }
        
        if long_range_corrs.is_empty() {
            0.0
        } else {
            long_range_corrs.iter().sum::<f64>() / long_range_corrs.len() as f64
        }
    }
    
    fn compute_superposition_index(&self) -> f64 {
        // Relations that are "in between" states (not fully 0 or 1)
        let mid_range: usize = self.relations.values()
            .filter(|r| r.strength > 0.3 && r.strength < 0.7)
            .count();
        
        mid_range as f64 / self.relations.len().max(1) as f64
    }
    
    fn compute_interference(&self) -> f64 {
        // Interference = correlated relations with opposite trends
        let mut interference_count = 0;
        let mut total_pairs = 0;
        
        for rel in self.relations.values() {
            for (partner_id, corr) in &rel.correlation_partners {
                if let Some(partner) = self.relations.get(partner_id) {
                    total_pairs += 1;
                    
                    // Interference: high correlation but opposite trends
                    if *corr > 0.5 && rel.trend * partner.trend < 0.0 {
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
    
    /// Activate a path (for memory formation)
    pub fn activate_path(&mut self, path: &[u64], strength: f64) {
        for window in path.windows(2) {
            let (a, b) = (window[0].min(window[1]), window[0].max(window[1]));
            
            // Find or create relation
            let rel_id = self.relations.iter()
                .find(|(_, r)| r.endpoints == (a, b))
                .map(|(&id, _)| id)
                .unwrap_or_else(|| self.create_relation(a, b));
            
            if let Some(rel) = self.relations.get_mut(&rel_id) {
                rel.strength = (rel.strength + strength).min(1.0);
            }
        }
    }
    
    /// Apply perturbation
    pub fn perturb(&mut self, magnitude: f64) {
        let mut rng = rand::thread_rng();
        for rel in self.relations.values_mut() {
            rel.strength += rng.gen_range(-magnitude..magnitude);
            rel.strength = rel.strength.clamp(0.0, 1.0);
        }
    }
    
    pub fn time(&self) -> f64 {
        self.time
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_memory_relation() {
        let mut rel = MemoryRelation::new(0, 1, 2);
        
        // Record history
        for i in 0..20 {
            rel.strength = 0.5 + 0.1 * (i as f64 * 0.1).sin();
            rel.record();
        }
        
        assert!(rel.has_memory());
        assert!(rel.persistence > 0.0);
    }
    
    #[test]
    fn test_emergence_chain() {
        let mut chain = EmergenceChain::new(30, 0.2);
        
        // Evolve
        for _ in 0..100 {
            chain.evolve(0.01);
        }
        
        let metrics = chain.metrics();
        assert!(metrics.n_relations > 0);
        assert!(metrics.avg_history_length > 0.0);
    }
    
    #[test]
    fn test_correlation_emergence() {
        let mut chain = EmergenceChain::new(20, 0.3);
        
        // Activate same paths repeatedly to create correlations
        let path1 = vec![0, 1, 2, 3];
        let path2 = vec![0, 1, 4, 5];  // Shares start with path1
        
        for _ in 0..50 {
            chain.activate_path(&path1, 0.1);
            chain.activate_path(&path2, 0.1);
            chain.evolve(0.01);
        }
        
        let metrics = chain.metrics();
        println!("Correlated pairs: {}", metrics.n_correlated_pairs);
        println!("Avg correlation: {:.4}", metrics.avg_correlation);
    }
}
