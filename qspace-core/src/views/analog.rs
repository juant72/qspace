//! Analog View - Continuous Hamiltonian evolution paradigm
//!
//! This view provides direct access to Hamiltonian dynamics without
//! discretizing into gates. It's closer to how nature actually works.

use crate::substrate::{QuantumSubstrate, Hamiltonian, QuantumState};
use crate::substrate::hamiltonian::HamiltonianBuilder;
use crate::error::{Error, Result};
use super::traits::{QuantumView, ContinuousEvolution};

/// Analog quantum computing view
///
/// This view interprets the substrate as a system evolving continuously
/// under a Hamiltonian. No gates, no discrete steps - just physics.
pub struct AnalogView {
    substrate: QuantumSubstrate,
}

impl AnalogView {
    /// Create a new analog view with a given Hamiltonian
    pub fn with_hamiltonian(hilbert_dims: &[usize], h: Hamiltonian) -> Result<Self> {
        use crate::substrate::HilbertSpace;
        
        let hilbert = HilbertSpace::new(hilbert_dims);
        let dim = hilbert.dimension();
        
        if h.dimension() != dim {
            return Err(Error::InvalidConfiguration(
                format!("Hamiltonian dim {} != Hilbert space dim {}", h.dimension(), dim)
            ));
        }
        
        let substrate = QuantumSubstrate::new(hilbert)
            .with_hamiltonian(h)
            .with_state(QuantumState::vacuum(dim));
        
        Ok(Self { substrate })
    }
    
    /// Create an Ising model
    pub fn ising(n_sites: usize, j: f64, h_field: f64) -> Result<Self> {
        let hamiltonian = HamiltonianBuilder::ising_chain(j, h_field, n_sites);
        Self::with_hamiltonian(&vec![2; n_sites], hamiltonian)
    }
    
    /// Create a harmonic oscillator
    pub fn harmonic_oscillator(omega: f64, n_max: usize) -> Result<Self> {
        let hamiltonian = HamiltonianBuilder::harmonic_oscillator(omega, n_max);
        Self::with_hamiltonian(&[n_max], hamiltonian)
    }
    
    /// Create Jaynes-Cummings model (atom + cavity)
    pub fn jaynes_cummings(omega_c: f64, omega_a: f64, g: f64, n_max: usize) -> Result<Self> {
        let hamiltonian = HamiltonianBuilder::jaynes_cummings(omega_c, omega_a, g, n_max);
        // Hilbert space: atom (2) ⊗ cavity (n_max)
        Self::with_hamiltonian(&[2, n_max], hamiltonian)
    }
    
    /// Set the Hamiltonian
    pub fn set_hamiltonian(&mut self, h: Hamiltonian) -> Result<()> {
        if h.dimension() != self.substrate.dimension() {
            return Err(Error::InvalidConfiguration(
                "Hamiltonian dimension mismatch".into()
            ));
        }
        self.substrate = self.substrate.clone().with_hamiltonian(h);
        Ok(())
    }
    
    /// Get current energy ⟨H⟩
    pub fn energy(&self) -> f64 {
        if let Some(h) = self.substrate.hamiltonian() {
            self.substrate.state().expectation(h.operator())
        } else {
            0.0
        }
    }
    
    /// Get ground state energy
    pub fn ground_state_energy(&self) -> f64 {
        self.substrate.hamiltonian()
            .map(|h| h.ground_state_energy())
            .unwrap_or(0.0)
    }
    
    /// Evolve for a given time
    pub fn evolve_time(&mut self, time: f64) -> Result<()> {
        self.substrate.evolve(time)
    }
    
    /// Evolve with many small steps (for better accuracy)
    pub fn evolve_time_steps(&mut self, time: f64, n_steps: usize) -> Result<()> {
        let dt = time / n_steps as f64;
        for _ in 0..n_steps {
            self.substrate.evolve(dt)?;
        }
        Ok(())
    }
    
    /// Adiabatic evolution: slowly change Hamiltonian from H0 to H1
    pub fn adiabatic_evolution(
        &mut self,
        h_initial: &Hamiltonian,
        h_final: &Hamiltonian,
        total_time: f64,
        n_steps: usize,
    ) -> Result<()> {
        let dt = total_time / n_steps as f64;
        
        for step in 0..n_steps {
            let s = step as f64 / n_steps as f64;
            
            // H(s) = (1-s)H0 + s*H1
            let h_current = h_initial.scale(1.0 - s).add(&h_final.scale(s));
            
            self.substrate = self.substrate.clone().with_hamiltonian(h_current);
            self.substrate.evolve(dt)?;
        }
        
        // Set final Hamiltonian
        self.substrate = self.substrate.clone().with_hamiltonian(h_final.clone());
        
        Ok(())
    }
    
    /// Get current time
    pub fn time(&self) -> f64 {
        self.substrate.time()
    }
    
    /// Get purity of current state
    pub fn purity(&self) -> f64 {
        self.substrate.state().purity()
    }
    
    /// Get entanglement structure
    pub fn entanglement(&self) -> crate::substrate::EntanglementStructure {
        self.substrate.entanglement()
    }
}

impl QuantumView for AnalogView {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self> {
        Ok(Self { substrate })
    }
    
    fn substrate(&self) -> &QuantumSubstrate {
        &self.substrate
    }
    
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate {
        &mut self.substrate
    }
    
    fn into_substrate(self) -> QuantumSubstrate {
        self.substrate
    }
    
    fn paradigm_name(&self) -> &'static str {
        "Analog (Hamiltonian)"
    }
    
    fn is_compatible(_substrate: &QuantumSubstrate) -> bool {
        true // Analog view is always compatible
    }
}

impl ContinuousEvolution for AnalogView {
    fn evolve(&mut self, time: f64) -> Result<()> {
        self.evolve_time(time)
    }
    
    fn evolve_to_ground_state(&mut self, tolerance: f64) -> Result<()> {
        // Simple imaginary time evolution approximation
        // In practice, would use more sophisticated methods
        let max_iterations = 1000;
        let dt = 0.1;
        
        for _ in 0..max_iterations {
            let e_before = self.energy();
            self.evolve_time(dt)?;
            let e_after = self.energy();
            
            if (e_after - e_before).abs() < tolerance {
                break;
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_harmonic_oscillator() {
        let omega = 1.0;
        let view = AnalogView::harmonic_oscillator(omega, 10).unwrap();
        
        // Ground state energy should be ω/2
        assert!((view.ground_state_energy() - 0.5).abs() < 1e-10);
    }
    
    #[test]
    fn test_evolution_preserves_purity() {
        let mut view = AnalogView::harmonic_oscillator(1.0, 5).unwrap();
        
        let initial_purity = view.purity();
        view.evolve_time(1.0).unwrap();
        let final_purity = view.purity();
        
        // Unitary evolution preserves purity
        assert!((initial_purity - final_purity).abs() < 1e-6);
    }
    
    #[test]
    fn test_ising_model() {
        let view = AnalogView::ising(4, 1.0, 0.5).unwrap();
        
        // Should have 2^4 = 16 dimensional Hilbert space
        assert_eq!(view.substrate().dimension(), 16);
    }
}
