//! VQE Example: Finding ground state energy of H2 molecule
//!
//! This example demonstrates the Variational Quantum Eigensolver (VQE)
//! algorithm using QSpace's local simulator.

use std::collections::HashMap;
use std::f64::consts::PI;

/// Simple quantum state simulator for VQE
struct VQESimulator {
    n_qubits: usize,
    state: Vec<(f64, f64)>, // (real, imag) amplitudes
}

impl VQESimulator {
    fn new(n_qubits: usize) -> Self {
        let dim = 1 << n_qubits;
        let mut state = vec![(0.0, 0.0); dim];
        state[0] = (1.0, 0.0);
        Self { n_qubits, state }
    }
    
    fn reset(&mut self) {
        for s in &mut self.state {
            *s = (0.0, 0.0);
        }
        self.state[0] = (1.0, 0.0);
    }
    
    fn ry(&mut self, qubit: usize, theta: f64) {
        let c = (theta / 2.0).cos();
        let s = (theta / 2.0).sin();
        let dim = self.state.len();
        let mut new_state = vec![(0.0, 0.0); dim];
        
        for i in 0..dim {
            let bit = (i >> qubit) & 1;
            let i0 = i & !(1 << qubit);
            let i1 = i | (1 << qubit);
            
            if bit == 0 {
                // |0⟩ -> cos(θ/2)|0⟩ + sin(θ/2)|1⟩
                // |1⟩ -> -sin(θ/2)|0⟩ + cos(θ/2)|1⟩
                let (r0, im0) = self.state[i0];
                let (r1, im1) = self.state[i1];
                
                new_state[i0] = (c * r0 - s * r1, c * im0 - s * im1);
                new_state[i1] = (s * r0 + c * r1, s * im0 + c * im1);
            }
        }
        
        self.state = new_state;
    }
    
    fn cx(&mut self, control: usize, target: usize) {
        let dim = self.state.len();
        let mut new_state = self.state.clone();
        
        for i in 0..dim {
            let ctrl_bit = (i >> control) & 1;
            if ctrl_bit == 1 {
                let j = i ^ (1 << target);
                new_state[i] = self.state[j];
                new_state[j] = self.state[i];
            }
        }
        
        self.state = new_state;
    }
    
    fn cz(&mut self, q1: usize, q2: usize) {
        let dim = self.state.len();
        for i in 0..dim {
            let b1 = (i >> q1) & 1;
            let b2 = (i >> q2) & 1;
            if b1 == 1 && b2 == 1 {
                self.state[i].0 *= -1.0;
                self.state[i].1 *= -1.0;
            }
        }
    }
    
    /// Expectation value of ZZ on qubits i, j
    fn expect_zz(&self, i: usize, j: usize) -> f64 {
        let mut exp = 0.0;
        for (k, &(re, im)) in self.state.iter().enumerate() {
            let prob = re * re + im * im;
            let bi = (k >> i) & 1;
            let bj = (k >> j) & 1;
            let parity = if bi == bj { 1.0 } else { -1.0 };
            exp += parity * prob;
        }
        exp
    }
    
    /// Expectation value of Z on qubit i
    fn expect_z(&self, i: usize) -> f64 {
        let mut exp = 0.0;
        for (k, &(re, im)) in self.state.iter().enumerate() {
            let prob = re * re + im * im;
            let bi = (k >> i) & 1;
            let parity = if bi == 0 { 1.0 } else { -1.0 };
            exp += parity * prob;
        }
        exp
    }
}

/// H2 Hamiltonian in STO-3G basis (simplified)
/// H = g0 I + g1 Z0 + g2 Z1 + g3 Z0Z1 + g4 X0X1 + g5 Y0Y1
struct H2Hamiltonian {
    g0: f64, // Identity coefficient
    g1: f64, // Z0
    g2: f64, // Z1
    g3: f64, // Z0Z1
    g4: f64, // X0X1
    g5: f64, // Y0Y1
}

impl H2Hamiltonian {
    /// H2 at equilibrium bond length (0.735 Å)
    fn equilibrium() -> Self {
        Self {
            g0: -1.0523732,
            g1: 0.39793742,
            g2: -0.39793742,
            g3: -0.0112801,
            g4: 0.18093119,
            g5: 0.18093119,
        }
    }
    
    /// Evaluate energy for a given state
    fn energy(&self, sim: &VQESimulator) -> f64 {
        // Z terms
        let z0 = sim.expect_z(0);
        let z1 = sim.expect_z(1);
        let z0z1 = sim.expect_zz(0, 1);
        
        // For X0X1 and Y0Y1, we need to measure in rotated basis
        // This is a simplification - in real VQE you'd run separate circuits
        // Here we compute directly from state vector
        
        let mut x0x1 = 0.0;
        let mut y0y1 = 0.0;
        
        for i in 0..sim.state.len() {
            for j in 0..sim.state.len() {
                let (ri, imi) = sim.state[i];
                let (rj, imj) = sim.state[j];
                
                // X0X1 flips both qubits
                if i ^ j == 3 { // Both bits flipped
                    x0x1 += ri * rj + imi * imj;
                }
                
                // Y0Y1 = -i*i * flip both = flip both with sign
                if i ^ j == 3 {
                    let sign = if (i & 1) == 0 { 1.0 } else { -1.0 };
                    let sign2 = if (i & 2) == 0 { 1.0 } else { -1.0 };
                    y0y1 += sign * sign2 * (ri * rj + imi * imj);
                }
            }
        }
        
        self.g0 + self.g1 * z0 + self.g2 * z1 + self.g3 * z0z1 + self.g4 * x0x1 + self.g5 * y0y1
    }
}

/// Hardware-efficient ansatz for 2 qubits
fn apply_ansatz(sim: &mut VQESimulator, params: &[f64]) {
    sim.reset();
    
    // Layer 1: Ry rotations
    sim.ry(0, params[0]);
    sim.ry(1, params[1]);
    
    // Entangling
    sim.cz(0, 1);
    
    // Layer 2: Ry rotations
    sim.ry(0, params[2]);
    sim.ry(1, params[3]);
}

/// Simple gradient descent optimizer
fn optimize_vqe(ham: &H2Hamiltonian, max_iter: usize) -> (Vec<f64>, f64) {
    let mut sim = VQESimulator::new(2);
    let mut params = vec![0.1, 0.1, 0.1, 0.1];
    let mut best_energy = f64::INFINITY;
    let mut best_params = params.clone();
    
    let learning_rate = 0.1;
    let epsilon = 0.01;
    
    println!("\n  Optimization Progress:");
    println!("  ─────────────────────────────────────────────");
    
    for iter in 0..max_iter {
        // Compute current energy
        apply_ansatz(&mut sim, &params);
        let energy = ham.energy(&sim);
        
        if energy < best_energy {
            best_energy = energy;
            best_params = params.clone();
        }
        
        if iter % 10 == 0 {
            println!("  Iter {:3}: E = {:.6} Ha", iter, energy);
        }
        
        // Compute gradient (finite differences)
        let mut gradient = vec![0.0; 4];
        for i in 0..4 {
            let mut params_plus = params.clone();
            params_plus[i] += epsilon;
            apply_ansatz(&mut sim, &params_plus);
            let e_plus = ham.energy(&sim);
            
            let mut params_minus = params.clone();
            params_minus[i] -= epsilon;
            apply_ansatz(&mut sim, &params_minus);
            let e_minus = ham.energy(&sim);
            
            gradient[i] = (e_plus - e_minus) / (2.0 * epsilon);
        }
        
        // Update parameters
        for i in 0..4 {
            params[i] -= learning_rate * gradient[i];
        }
        
        // Check convergence
        let grad_norm: f64 = gradient.iter().map(|g| g * g).sum::<f64>().sqrt();
        if grad_norm < 1e-6 {
            println!("  Converged at iteration {}", iter);
            break;
        }
    }
    
    (best_params, best_energy)
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     VQE Example: H2 Ground State Energy                          ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Problem: Find ground state energy of H2 molecule");
    println!("  Method:  Variational Quantum Eigensolver (VQE)");
    println!("  Ansatz:  Hardware-efficient (2 layers, 4 parameters)");
    println!("  Qubits:  2\n");

    let ham = H2Hamiltonian::equilibrium();
    
    println!("  H2 Hamiltonian (STO-3G basis):");
    println!("  H = {:.4} I + {:.4} Z₀ + {:.4} Z₁", ham.g0, ham.g1, ham.g2);
    println!("      + {:.4} Z₀Z₁ + {:.4} X₀X₁ + {:.4} Y₀Y₁", ham.g3, ham.g4, ham.g5);
    
    // Run VQE optimization
    let (optimal_params, vqe_energy) = optimize_vqe(&ham, 200);
    
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("RESULTS");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Optimal Parameters:");
    for (i, p) in optimal_params.iter().enumerate() {
        println!("    θ{} = {:.4} rad ({:.1}°)", i, p, p * 180.0 / PI);
    }
    
    println!("\n  ┌─────────────────────────┬──────────────────┐");
    println!("  │ Method                  │ Energy (Ha)      │");
    println!("  ├─────────────────────────┼──────────────────┤");
    println!("  │ VQE Result              │ {:>16.6} │", vqe_energy);
    println!("  │ Exact (FCI)             │ {:>16.6} │", -1.1373);
    println!("  │ Hartree-Fock            │ {:>16.6} │", -1.1167);
    println!("  └─────────────────────────┴──────────────────┘");
    
    let error = (vqe_energy - (-1.1373)).abs();
    let chemical_accuracy = 0.0016; // 1 kcal/mol
    
    println!("\n  Error from exact: {:.6} Ha ({:.2} mHa)", error, error * 1000.0);
    
    if error < chemical_accuracy {
        println!("  ✓ Within chemical accuracy (< 1.6 mHa)");
    } else {
        println!("  ○ Above chemical accuracy (need more optimization)");
    }
    
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  VQE successfully finds an approximation to the ground state");
    println!("  energy of H2. The variational principle guarantees that our");
    println!("  result is always an upper bound to the true ground state.");
    println!();
    println!("  Key VQE components demonstrated:");
    println!("    1. Parameterized quantum circuit (ansatz)");
    println!("    2. Hamiltonian expectation value measurement");
    println!("    3. Classical optimization loop");
    println!();
}
