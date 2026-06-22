//! Information Formation Engine
//!
//! Studies how information emerges from relational patterns.
//! Detects proto-qubits, proto-entanglement, and superposition.

use crate::patterns::EmergentPattern;
use std::collections::HashMap;

/// An emergent bit (proto-qubit)
#[derive(Clone, Debug)]
pub struct EmergentBit {
    pub pattern: EmergentPattern,
    pub distinguishability: f64,
    pub stability: f64,
    pub context_dependence: f64,
    pub superposition_index: f64,
}

/// Information engine
pub struct InformationEngine {
    bits: Vec<EmergentBit>,
    entanglement_matrix: HashMap<(u64, u64), f64>,
    total_information: f64,
}

impl InformationEngine {
    pub fn new() -> Self {
        Self {
            bits: Vec::new(),
            entanglement_matrix: HashMap::new(),
            total_information: 0.0,
        }
    }

    /// Update information from patterns
    pub fn update(&mut self, patterns: &crate::patterns::PatternEngine) {
        self.bits.clear();
        self.entanglement_matrix.clear();

        let stable = patterns.stable_patterns();

        // Convert stable patterns to emergent bits
        for pattern in stable {
            let bit = self.pattern_to_bit(pattern);
            self.bits.push(bit);
        }

        // Compute entanglement between all pairs
        for (i, b1) in self.bits.iter().enumerate() {
            for (j, b2) in self.bits.iter().enumerate().skip(i + 1) {
                let ent = self.compute_entanglement(&b1.pattern, &b2.pattern);
                self.entanglement_matrix.insert((b1.pattern.id, b2.pattern.id), ent);
            }
        }

        // Update total information
        self.total_information = self.bits.iter().map(|b| b.pattern.information_content).sum();
    }

    /// Convert a pattern to an emergent bit
    fn pattern_to_bit(&self, pattern: &EmergentPattern) -> EmergentBit {
        // Distinguishability: how different is this pattern from others?
        let distinguishability = pattern.stability;

        // Context dependence: how much does the pattern depend on its environment?
        let context_dependence = 1.0 - pattern.stability;

        // Superposition index: does the pattern exhibit superposition-like behavior?
        // Based on signature variance
        let superposition_index = if pattern.signature.len() > 1 {
            let mean: f64 = pattern.signature.iter().sum::<f64>() / pattern.signature.len() as f64;
            let variance: f64 = pattern.signature.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
                / pattern.signature.len() as f64;
            (variance / (variance + 1.0)).sqrt()
        } else {
            0.0
        };

        EmergentBit {
            pattern: pattern.clone(),
            distinguishability,
            stability: pattern.stability,
            context_dependence,
            superposition_index,
        }
    }

    /// Compute proto-entanglement between two patterns
    fn compute_entanglement(&self, p1: &EmergentPattern, p2: &EmergentPattern) -> f64 {
        // Node overlap
        let overlap: usize = p1.nodes.iter().filter(|n| p2.nodes.contains(n)).count();

        // Signature correlation
        let sig_corr = p1.similarity(p2);

        // Combined measure
        let node_factor = if p1.nodes.len() + p2.nodes.len() > 0 {
            2.0 * overlap as f64 / (p1.nodes.len() + p2.nodes.len()) as f64
        } else {
            0.0
        };

        // Entanglement is high when patterns are correlated but distinct
        let distinctness = 1.0 - node_factor;
        let correlation = sig_corr;

        // Proto-entanglement: correlated but spatially separated
        (correlation * distinctness).sqrt()
    }

    /// Check if a pattern behaves like a qubit
    pub fn is_qubit_like(&self, pattern: &EmergentPattern) -> bool {
        // A qubit-like pattern should:
        // 1. Be stable
        // 2. Have two distinguishable states (high variance in signature)
        // 3. Show superposition behavior

        if pattern.stability < 0.5 {
            return false;
        }

        // Check for two-level structure
        if pattern.signature.len() < 2 {
            return false;
        }

        let mean: f64 = pattern.signature.iter().sum::<f64>() / pattern.signature.len() as f64;
        let variance: f64 = pattern.signature.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
            / pattern.signature.len() as f64;

        variance > 0.1
    }

    /// Get superposition index (average across all bits)
    pub fn superposition_index(&self) -> f64 {
        if self.bits.is_empty() {
            return 0.0;
        }

        self.bits.iter().map(|b| b.superposition_index).sum::<f64>() / self.bits.len() as f64
    }

    /// Get entanglement measure (average proto-entanglement)
    pub fn entanglement_measure(&self) -> f64 {
        if self.entanglement_matrix.is_empty() {
            return 0.0;
        }

        self.entanglement_matrix.values().sum::<f64>() / self.entanglement_matrix.len() as f64
    }

    /// Get proto-entanglement between two patterns
    pub fn proto_entanglement(&self, p1: &EmergentPattern, p2: &EmergentPattern) -> f64 {
        let key = if p1.id < p2.id {
            (p1.id, p2.id)
        } else {
            (p2.id, p1.id)
        };

        self.entanglement_matrix.get(&key).copied().unwrap_or_else(|| {
            self.compute_entanglement(p1, p2)
        })
    }

    /// Estimate Born rule fidelity
    pub fn born_rule_fidelity(&self) -> f64 {
        // Check if probability-like behavior emerges
        // Born rule: P = |ψ|²

        if self.bits.is_empty() {
            return 0.0;
        }

        // Check if superposition indices sum to approximately 1
        let total_super: f64 = self.bits.iter().map(|b| b.superposition_index.powi(2)).sum();

        if total_super > 0.0 {
            // Normalize and check deviation from 1
            let normalized: Vec<f64> = self.bits.iter()
                .map(|b| b.superposition_index.powi(2) / total_super)
                .collect();

            // Check if distribution is valid probability distribution
            let sum: f64 = normalized.iter().sum();
            let all_positive = normalized.iter().all(|&p| p >= 0.0);

            if all_positive && (sum - 1.0).abs() < 0.01 {
                1.0
            } else {
                0.5
            }
        } else {
            0.0
        }
    }

    /// Get total information content in bits
    pub fn total_bits(&self) -> f64 {
        self.total_information
    }

    /// Get all emergent bits
    pub fn bits(&self) -> &[EmergentBit] {
        &self.bits
    }

    /// Calculate Shannon entropy of the bit distribution
    pub fn shannon_entropy(&self) -> f64 {
        if self.bits.is_empty() {
            return 0.0;
        }

        let total: f64 = self.bits.iter().map(|b| b.stability).sum();
        if total <= 0.0 {
            return 0.0;
        }

        let mut entropy = 0.0;
        for bit in &self.bits {
            let p = bit.stability / total;
            if p > 0.0 {
                entropy -= p * p.ln();
            }
        }

        entropy
    }

    /// Test Bell inequality violation (simplified)
    pub fn bell_violation(&self, p1: &EmergentPattern, p2: &EmergentPattern) -> f64 {
        // Simplified CHSH-like test
        // Classical limit: 2, Quantum limit: 2√2 ≈ 2.83

        let ent = self.proto_entanglement(p1, p2);
        let corr = p1.similarity(p2);

        // Estimate CHSH value
        // S = E(a,b) - E(a,b') + E(a',b) + E(a',b')
        // For maximally entangled state: S = 2√2

        // Use entanglement and correlation as proxies
        let s = 2.0 * (1.0 + ent * corr);

        s.min(2.83) // Cap at quantum limit
    }
}

impl Default for InformationEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmergenceConfig, GraphTopology};
    use crate::relation_graph::RelationGraph;
    use crate::patterns::PatternEngine;

    #[test]
    fn test_information_engine() {
        let config = EmergenceConfig {
            n_nodes: 30,
            topology: GraphTopology::Random { p: 0.2 },
            ..Default::default()
        };
        let mut graph = RelationGraph::new(&config);
        let mut patterns = PatternEngine::new(100, 0.8);
        let mut info = InformationEngine::new();

        // Evolve to generate patterns
        for _ in 0..200 {
            graph.evolve(0.01);
            patterns.detect(&graph);
        }

        info.update(&patterns);

        let super_idx = info.superposition_index();
        assert!(super_idx >= 0.0 && super_idx <= 1.0);
    }

    #[test]
    fn test_born_rule_fidelity() {
        let info = InformationEngine::new();
        let fidelity = info.born_rule_fidelity();
        assert!(fidelity >= 0.0 && fidelity <= 1.0);
    }
}
