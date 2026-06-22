//! Hilbert Space - The arena where quantum states live
//!
//! This module defines Hilbert spaces in a paradigm-agnostic way.
//! A Hilbert space is simply a complex vector space with an inner product.
//! It can be decomposed into subsystems (tensor product structure).

use std::fmt;

/// A Hilbert space - the mathematical arena for quantum states
#[derive(Clone, Debug)]
pub struct HilbertSpace {
    /// Dimensions of each subsystem
    subsystem_dims: Vec<usize>,
    /// Total dimension (product of subsystem dims)
    total_dim: usize,
    /// Optional labels for subsystems
    labels: Vec<String>,
}

/// A subsystem within a larger Hilbert space
#[derive(Clone, Debug)]
pub struct Subsystem {
    /// Index in the parent Hilbert space
    pub index: usize,
    /// Dimension of this subsystem
    pub dimension: usize,
    /// Optional label
    pub label: Option<String>,
}

impl HilbertSpace {
    /// Create a Hilbert space from subsystem dimensions
    ///
    /// # Example
    /// ```ignore
    /// // Three 2-dimensional subsystems (like 3 qubits, but we don't call them that)
    /// let h = HilbertSpace::new(&[2, 2, 2]);
    /// assert_eq!(h.dimension(), 8);
    /// ```
    pub fn new(subsystem_dims: &[usize]) -> Self {
        let total_dim = subsystem_dims.iter().product();
        let labels = (0..subsystem_dims.len())
            .map(|i| format!("s{}", i))
            .collect();
        
        Self {
            subsystem_dims: subsystem_dims.to_vec(),
            total_dim,
            labels,
        }
    }
    
    /// Create with custom labels
    pub fn with_labels(subsystem_dims: &[usize], labels: Vec<String>) -> Self {
        assert_eq!(subsystem_dims.len(), labels.len());
        let total_dim = subsystem_dims.iter().product();
        
        Self {
            subsystem_dims: subsystem_dims.to_vec(),
            total_dim,
            labels,
        }
    }
    
    /// Create a single subsystem (no tensor product structure)
    pub fn single(dim: usize) -> Self {
        Self::new(&[dim])
    }
    
    /// Create tensor product of identical subsystems
    pub fn tensor_power(dim: usize, n: usize) -> Self {
        Self::new(&vec![dim; n])
    }
    
    /// Total dimension of the Hilbert space
    pub fn dimension(&self) -> usize {
        self.total_dim
    }
    
    /// Number of subsystems
    pub fn num_subsystems(&self) -> usize {
        self.subsystem_dims.len()
    }
    
    /// Get dimensions of all subsystems
    pub fn subsystem_dims(&self) -> &[usize] {
        &self.subsystem_dims
    }
    
    /// Get dimension of a specific subsystem
    pub fn subsystem_dim(&self, index: usize) -> Option<usize> {
        self.subsystem_dims.get(index).copied()
    }
    
    /// Get subsystem by index
    pub fn subsystem(&self, index: usize) -> Option<Subsystem> {
        if index < self.subsystem_dims.len() {
            Some(Subsystem {
                index,
                dimension: self.subsystem_dims[index],
                label: Some(self.labels[index].clone()),
            })
        } else {
            None
        }
    }
    
    /// Get subsystem by label
    pub fn subsystem_by_label(&self, label: &str) -> Option<Subsystem> {
        self.labels.iter()
            .position(|l| l == label)
            .and_then(|i| self.subsystem(i))
    }
    
    /// Get all labels
    pub fn labels(&self) -> &[String] {
        &self.labels
    }
    
    /// Convert flat index to multi-index
    pub fn flat_to_multi(&self, flat: usize) -> Vec<usize> {
        let mut indices = vec![0; self.subsystem_dims.len()];
        let mut remaining = flat;
        
        for i in (0..self.subsystem_dims.len()).rev() {
            indices[i] = remaining % self.subsystem_dims[i];
            remaining /= self.subsystem_dims[i];
        }
        
        indices
    }
    
    /// Convert multi-index to flat index
    pub fn multi_to_flat(&self, indices: &[usize]) -> usize {
        let mut flat = 0;
        let mut stride = 1;
        
        for i in (0..self.subsystem_dims.len()).rev() {
            flat += indices[i] * stride;
            stride *= self.subsystem_dims[i];
        }
        
        flat
    }
    
    /// Check if all subsystems have the same dimension
    pub fn is_homogeneous(&self) -> bool {
        if self.subsystem_dims.is_empty() {
            return true;
        }
        let first = self.subsystem_dims[0];
        self.subsystem_dims.iter().all(|&d| d == first)
    }
    
    /// Check if this is a "qubit-like" space (all dims = 2)
    pub fn is_qubit_compatible(&self) -> bool {
        self.subsystem_dims.iter().all(|&d| d == 2)
    }
    
    /// Check if this is a bosonic space (all dims > 2, representing Fock truncation)
    pub fn is_bosonic_compatible(&self) -> bool {
        self.subsystem_dims.iter().all(|&d| d > 2)
    }
}

impl fmt::Display for HilbertSpace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.subsystem_dims.len() == 1 {
            write!(f, "ℋ({})", self.subsystem_dims[0])
        } else {
            let dims: Vec<String> = self.subsystem_dims.iter()
                .map(|d| d.to_string())
                .collect();
            write!(f, "ℋ({}) = ⊗[{}]", self.total_dim, dims.join("×"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_single_space() {
        let h = HilbertSpace::single(5);
        assert_eq!(h.dimension(), 5);
        assert_eq!(h.num_subsystems(), 1);
    }
    
    #[test]
    fn test_tensor_product() {
        let h = HilbertSpace::new(&[2, 3, 4]);
        assert_eq!(h.dimension(), 24);
        assert_eq!(h.num_subsystems(), 3);
    }
    
    #[test]
    fn test_index_conversion() {
        let h = HilbertSpace::new(&[2, 3]);
        
        // |0,0⟩ → 0
        assert_eq!(h.multi_to_flat(&[0, 0]), 0);
        // |0,1⟩ → 1
        assert_eq!(h.multi_to_flat(&[0, 1]), 1);
        // |1,0⟩ → 3
        assert_eq!(h.multi_to_flat(&[1, 0]), 3);
        
        // Reverse
        assert_eq!(h.flat_to_multi(0), vec![0, 0]);
        assert_eq!(h.flat_to_multi(1), vec![0, 1]);
        assert_eq!(h.flat_to_multi(3), vec![1, 0]);
    }
    
    #[test]
    fn test_qubit_compatible() {
        let h1 = HilbertSpace::tensor_power(2, 5);
        assert!(h1.is_qubit_compatible());
        
        let h2 = HilbertSpace::new(&[2, 3, 2]);
        assert!(!h2.is_qubit_compatible());
    }
}
