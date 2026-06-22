//! Tutorial 01: Hello Quantum
//!
//! This tutorial introduces the basic concepts of QSpace:
//! - Creating a quantum substrate
//! - Initializing quantum states
//! - Measuring observables
//!
//! # Physical Background
//!
//! We simulate a simple two-level system (qubit) and observe its behavior.
//! The qubit can be in state |0⟩, |1⟩, or any superposition α|0⟩ + β|1⟩.

use qspace_core::substrate::{QuantumSubstrate, HilbertSpace, QuantumState};
use qspace_core::views::{QubitView, Gate};
use qspace_core::error::Result;

fn main() -> Result<()> {
    println!("=== Tutorial 01: Hello Quantum ===\n");
    
    // Step 1: Create a single qubit
    // A qubit lives in a 2-dimensional Hilbert space
    println!("Step 1: Creating a single qubit...");
    
    let mut qubit = QubitView::new(1)?;
    println!("  Created qubit in state |0⟩");
    println!("  Hilbert space dimension: 2\n");
    
    // Step 2: Check the initial state
    // The qubit starts in the ground state |0⟩
    println!("Step 2: Measuring initial state...");
    
    let prob_0 = qubit.probability(0, 0); // P(qubit 0 = |0⟩)
    let prob_1 = qubit.probability(0, 1); // P(qubit 0 = |1⟩)
    
    println!("  P(|0⟩) = {:.4}", prob_0);
    println!("  P(|1⟩) = {:.4}", prob_1);
    println!("  State is |0⟩ as expected\n");
    
    // Step 3: Apply a Hadamard gate
    // H|0⟩ = (|0⟩ + |1⟩)/√2 creates a superposition
    println!("Step 3: Applying Hadamard gate...");
    
    qubit.apply(Gate::H, 0)?;
    
    let prob_0 = qubit.probability(0, 0);
    let prob_1 = qubit.probability(0, 1);
    
    println!("  After H gate:");
    println!("  P(|0⟩) = {:.4}", prob_0);
    println!("  P(|1⟩) = {:.4}", prob_1);
    println!("  State is (|0⟩ + |1⟩)/√2 - equal superposition!\n");
    
    // Step 4: Apply an X gate (NOT gate)
    // X flips |0⟩ ↔ |1⟩
    println!("Step 4: Applying X gate (NOT)...");
    
    // First reset to |0⟩
    let mut qubit = QubitView::new(1)?;
    qubit.apply(Gate::X, 0)?;
    
    let prob_0 = qubit.probability(0, 0);
    let prob_1 = qubit.probability(0, 1);
    
    println!("  After X gate on |0⟩:");
    println!("  P(|0⟩) = {:.4}", prob_0);
    println!("  P(|1⟩) = {:.4}", prob_1);
    println!("  State is |1⟩ - the qubit was flipped!\n");
    
    // Step 5: Measure purity
    // A pure state has purity = 1
    println!("Step 5: Checking state purity...");
    
    let purity = qubit.substrate().state().purity();
    println!("  Purity = {:.4}", purity);
    println!("  (Pure states have purity = 1.0)\n");
    
    println!("=== Tutorial Complete ===");
    println!("\nKey concepts learned:");
    println!("  - Qubits live in 2D Hilbert space");
    println!("  - States can be |0⟩, |1⟩, or superpositions");
    println!("  - Gates transform quantum states");
    println!("  - Probabilities come from |amplitude|²");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tutorial_runs() {
        assert!(main().is_ok());
    }
}
