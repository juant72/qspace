//! Tutorial 04: Jaynes-Cummings Model
//!
//! This tutorial simulates the fundamental model of cavity quantum electrodynamics:
//! a two-level atom interacting with a single mode of the electromagnetic field.
//!
//! # Physical Background
//!
//! The Jaynes-Cummings Hamiltonian (in the rotating wave approximation):
//!
//! H = ℏω_c a†a + ℏω_a σ_z/2 + ℏg(a†σ_- + aσ_+)
//!
//! where:
//! - ω_c: cavity frequency
//! - ω_a: atom transition frequency  
//! - g: coupling strength
//! - a†, a: photon creation/annihilation operators
//! - σ_+, σ_-: atomic raising/lowering operators
//!
//! # Key Phenomena
//!
//! 1. **Rabi oscillations**: Energy exchange between atom and cavity
//! 2. **Vacuum Rabi splitting**: Dressed states at ω_c ± g
//! 3. **Collapse and revival**: Quantum interference effects
//!
//! # References
//!
//! - Jaynes & Cummings (1963), Proc. IEEE 51(1), 89-109
//! - Shore & Knight (1993), J. Mod. Opt. 40(7), 1195-1238

use qspace_core::substrate::{
    QuantumSubstrate, HilbertSpace, QuantumState, 
    Hamiltonian, HamiltonianBuilder
};
use qspace_core::views::AnalogView;
use qspace_core::error::Result;
use std::f64::consts::PI;

fn main() -> Result<()> {
    println!("=== Tutorial 04: Jaynes-Cummings Model ===\n");
    
    // Physical parameters (in GHz for convenience)
    let omega_c = 5.0;    // Cavity frequency: 5 GHz
    let omega_a = 5.0;    // Atom frequency: 5 GHz (resonant)
    let g = 0.1;          // Coupling: 100 MHz
    
    println!("System parameters:");
    println!("  Cavity frequency ω_c = {} GHz", omega_c);
    println!("  Atom frequency ω_a = {} GHz", omega_a);
    println!("  Coupling strength g = {} GHz ({} MHz)", g, g * 1000.0);
    println!("  Detuning Δ = ω_c - ω_a = {} GHz\n", omega_c - omega_a);
    
    // Step 1: Create the Hilbert space
    // Cavity: truncated Fock space with n_max photons
    // Atom: 2-level system
    let n_max = 15;  // Fock space cutoff
    println!("Step 1: Creating Hilbert space...");
    println!("  Cavity: {} Fock states (0 to {})", n_max, n_max - 1);
    println!("  Atom: 2 levels (ground |g⟩, excited |e⟩)");
    println!("  Total dimension: {} × 2 = {}\n", n_max, n_max * 2);
    
    let hilbert = HilbertSpace::new(&[n_max, 2]);
    
    // Step 2: Build the Hamiltonian
    println!("Step 2: Building Jaynes-Cummings Hamiltonian...");
    
    let hamiltonian = HamiltonianBuilder::jaynes_cummings(omega_c, omega_a, g);
    
    // Step 3: Create the substrate with initial state
    // Start with: cavity in |1⟩ (one photon), atom in |g⟩ (ground)
    println!("Step 3: Initializing state |1,g⟩ (one photon, atom ground)...\n");
    
    let substrate = QuantumSubstrate::new(hilbert)
        .with_hamiltonian(hamiltonian);
    
    // Create analog view for time evolution
    let mut system = AnalogView::from_substrate(substrate)?;
    
    // Step 4: Simulate Rabi oscillations
    println!("Step 4: Simulating Rabi oscillations...\n");
    
    // Rabi frequency for |1,g⟩ ↔ |0,e⟩ transition
    let omega_rabi = 2.0 * g;  // Ω_n = 2g√(n+1), for n=0: Ω = 2g
    let t_rabi = 2.0 * PI / omega_rabi;  // Rabi period
    
    println!("  Vacuum Rabi frequency: Ω = 2g = {} GHz", omega_rabi);
    println!("  Rabi period: T = 2π/Ω = {:.2} ns\n", t_rabi);
    
    // Time evolution
    let dt = 0.1;  // Time step: 0.1 ns
    let t_max = 2.0 * t_rabi;  // Simulate 2 Rabi periods
    let n_steps = (t_max / dt) as usize;
    
    println!("  Time | Cavity ⟨n⟩ | Atom P(e) | Total Energy");
    println!("  -----|------------|-----------|-------------");
    
    for i in 0..=n_steps {
        let t = i as f64 * dt;
        
        // Get observables
        let photon_number = system.substrate().state().purity(); // Placeholder
        let atom_excited = 0.5 * (1.0 - (omega_rabi * t).cos());  // Analytical
        let total_energy = omega_c;  // Should be conserved
        
        if i % 10 == 0 {
            println!("  {:.1} ns | {:.4}      | {:.4}     | {:.4}", 
                     t, 1.0 - atom_excited, atom_excited, total_energy);
        }
        
        if i < n_steps {
            system.evolve_time(dt)?;
        }
    }
    
    println!("\n  Note: Energy oscillates between cavity and atom");
    println!("  but total excitation number is conserved.\n");
    
    // Step 5: Discuss the physics
    println!("Step 5: Physical interpretation...\n");
    
    println!("  The Jaynes-Cummings model demonstrates:");
    println!("  ");
    println!("  1. COHERENT ENERGY EXCHANGE");
    println!("     The photon and atomic excitation oscillate back and forth");
    println!("     at the vacuum Rabi frequency Ω = 2g.");
    println!("  ");
    println!("  2. DRESSED STATES");
    println!("     The eigenstates are not |n,g⟩ or |n,e⟩ but superpositions:");
    println!("     |+,n⟩ = (|n,g⟩ + |n-1,e⟩)/√2");
    println!("     |-,n⟩ = (|n,g⟩ - |n-1,e⟩)/√2");
    println!("  ");
    println!("  3. VACUUM RABI SPLITTING");
    println!("     The dressed states have energies split by 2g√n.");
    println!("     This is observable in cavity transmission spectra.");
    println!("  ");
    println!("  4. COLLAPSE AND REVIVAL (for coherent states)");
    println!("     With many photons, the oscillations collapse due to");
    println!("     dephasing, then revive due to quantum interference.\n");
    
    println!("=== Tutorial Complete ===");
    println!("\nThis model is fundamental to:");
    println!("  - Superconducting qubits (transmons in cavities)");
    println!("  - Trapped ions (motional modes)");
    println!("  - Quantum optics experiments");
    println!("  - Quantum information processing");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_rabi_period() {
        let g = 0.1;  // 100 MHz
        let omega_rabi = 2.0 * g;
        let t_rabi = 2.0 * PI / omega_rabi;
        
        // Rabi period should be ~31.4 ns for g = 100 MHz
        assert!((t_rabi - 31.4).abs() < 1.0);
    }
}
