//! QAOA Example: MaxCut Problem
//!
//! This example demonstrates the Quantum Approximate Optimization Algorithm
//! (QAOA) for solving the MaxCut problem on a small graph.

use std::collections::HashMap;
use std::f64::consts::PI;

/// Simple quantum state simulator for QAOA
struct QAOASimulator {
    n_qubits: usize,
    state: Vec<(f64, f64)>, // (real, imag) amplitudes
}

impl QAOASimulator {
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
    
    /// Apply Hadamard to all qubits (initial superposition)
    fn hadamard_all(&mut self) {
        let sqrt2 = 1.0 / 2.0_f64.sqrt();
        
        for q in 0..self.n_qubits {
            let dim = self.state.len();
            let mut new_state = vec![(0.0, 0.0); dim];
            
            for i in 0..dim {
                let bit = (i >> q) & 1;
                let i0 = i & !(1 << q);
                let i1 = i | (1 << q);
                
                if bit == 0 {
                    let (r0, im0) = self.state[i0];
                    let (r1, im1) = self.state[i1];
                    
                    new_state[i0] = (sqrt2 * (r0 + r1), sqrt2 * (im0 + im1));
                    new_state[i1] = (sqrt2 * (r0 - r1), sqrt2 * (im0 - im1));
                }
            }
            
            self.state = new_state;
        }
    }
    
    /// Apply exp(-i * gamma * Z_i Z_j) for edge (i, j)
    fn apply_zz(&mut self, i: usize, j: usize, gamma: f64) {
        for k in 0..self.state.len() {
            let bi = (k >> i) & 1;
            let bj = (k >> j) & 1;
            let parity = if bi == bj { 1.0 } else { -1.0 };
            
            // exp(-i * gamma * parity) = cos(gamma * parity) - i * sin(gamma * parity)
            let angle = gamma * parity;
            let c = angle.cos();
            let s = angle.sin();
            
            let (re, im) = self.state[k];
            self.state[k] = (c * re + s * im, c * im - s * re);
        }
    }
    
    /// Apply exp(-i * beta * X_i) = Rx(2*beta) to qubit i
    fn apply_rx(&mut self, qubit: usize, beta: f64) {
        let c = beta.cos();
        let s = beta.sin();
        let dim = self.state.len();
        let mut new_state = vec![(0.0, 0.0); dim];
        
        for i in 0..dim {
            let bit = (i >> qubit) & 1;
            let i0 = i & !(1 << qubit);
            let i1 = i | (1 << qubit);
            
            if bit == 0 {
                let (r0, im0) = self.state[i0];
                let (r1, im1) = self.state[i1];
                
                // Rx(theta) = [[cos(θ/2), -i*sin(θ/2)], [-i*sin(θ/2), cos(θ/2)]]
                new_state[i0] = (c * r0 + s * im1, c * im0 - s * r1);
                new_state[i1] = (c * r1 + s * im0, c * im1 - s * r0);
            }
        }
        
        self.state = new_state;
    }
    
    /// Get probabilities
    fn probabilities(&self) -> Vec<f64> {
        self.state.iter().map(|(re, im)| re * re + im * im).collect()
    }
    
    /// Sample from the distribution
    fn sample(&self) -> usize {
        let probs = self.probabilities();
        let r: f64 = rand::random();
        let mut cumulative = 0.0;
        
        for (i, &p) in probs.iter().enumerate() {
            cumulative += p;
            if r < cumulative {
                return i;
            }
        }
        
        probs.len() - 1
    }
}

/// Graph for MaxCut
struct Graph {
    n_vertices: usize,
    edges: Vec<(usize, usize)>,
}

impl Graph {
    fn new(n_vertices: usize, edges: Vec<(usize, usize)>) -> Self {
        Self { n_vertices, edges }
    }
    
    /// Triangle graph
    fn triangle() -> Self {
        Self::new(3, vec![(0, 1), (1, 2), (0, 2)])
    }
    
    /// Square graph
    fn square() -> Self {
        Self::new(4, vec![(0, 1), (1, 2), (2, 3), (3, 0)])
    }
    
    /// Pentagon graph
    fn pentagon() -> Self {
        Self::new(5, vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)])
    }
    
    /// Compute cut value for a bitstring
    fn cut_value(&self, bitstring: usize) -> usize {
        let mut cut = 0;
        for &(i, j) in &self.edges {
            let bi = (bitstring >> i) & 1;
            let bj = (bitstring >> j) & 1;
            if bi != bj {
                cut += 1;
            }
        }
        cut
    }
    
    /// Find maximum cut by brute force
    fn max_cut_brute_force(&self) -> (usize, usize) {
        let mut best_cut = 0;
        let mut best_bitstring = 0;
        
        for bs in 0..(1 << self.n_vertices) {
            let cut = self.cut_value(bs);
            if cut > best_cut {
                best_cut = cut;
                best_bitstring = bs;
            }
        }
        
        (best_bitstring, best_cut)
    }
}

/// Run QAOA circuit
fn run_qaoa(graph: &Graph, gammas: &[f64], betas: &[f64]) -> QAOASimulator {
    let p = gammas.len();
    let mut sim = QAOASimulator::new(graph.n_vertices);
    
    // Initial superposition
    sim.hadamard_all();
    
    // QAOA layers
    for layer in 0..p {
        // Cost layer: exp(-i * gamma * C)
        for &(i, j) in &graph.edges {
            sim.apply_zz(i, j, gammas[layer]);
        }
        
        // Mixer layer: exp(-i * beta * B)
        for q in 0..graph.n_vertices {
            sim.apply_rx(q, betas[layer]);
        }
    }
    
    sim
}

/// Compute expected cut value
fn expected_cut(graph: &Graph, sim: &QAOASimulator) -> f64 {
    let probs = sim.probabilities();
    let mut expected = 0.0;
    
    for (bs, &p) in probs.iter().enumerate() {
        expected += p * graph.cut_value(bs) as f64;
    }
    
    expected
}

/// Optimize QAOA parameters
fn optimize_qaoa(graph: &Graph, p: usize, max_iter: usize) -> (Vec<f64>, Vec<f64>, f64) {
    let mut gammas = vec![0.5; p];
    let mut betas = vec![0.5; p];
    let mut best_expected = 0.0;
    let mut best_gammas = gammas.clone();
    let mut best_betas = betas.clone();
    
    let learning_rate = 0.1;
    let epsilon = 0.01;
    
    println!("\n  Optimization Progress (p={}):", p);
    println!("  ─────────────────────────────────────────────");
    
    for iter in 0..max_iter {
        let sim = run_qaoa(graph, &gammas, &betas);
        let exp_cut = expected_cut(graph, &sim);
        
        if exp_cut > best_expected {
            best_expected = exp_cut;
            best_gammas = gammas.clone();
            best_betas = betas.clone();
        }
        
        if iter % 20 == 0 {
            println!("  Iter {:3}: ⟨C⟩ = {:.4}", iter, exp_cut);
        }
        
        // Gradient for gammas
        for i in 0..p {
            let mut g_plus = gammas.clone();
            g_plus[i] += epsilon;
            let sim_plus = run_qaoa(graph, &g_plus, &betas);
            let exp_plus = expected_cut(graph, &sim_plus);
            
            let mut g_minus = gammas.clone();
            g_minus[i] -= epsilon;
            let sim_minus = run_qaoa(graph, &g_minus, &betas);
            let exp_minus = expected_cut(graph, &sim_minus);
            
            gammas[i] += learning_rate * (exp_plus - exp_minus) / (2.0 * epsilon);
        }
        
        // Gradient for betas
        for i in 0..p {
            let mut b_plus = betas.clone();
            b_plus[i] += epsilon;
            let sim_plus = run_qaoa(graph, &gammas, &b_plus);
            let exp_plus = expected_cut(graph, &sim_plus);
            
            let mut b_minus = betas.clone();
            b_minus[i] -= epsilon;
            let sim_minus = run_qaoa(graph, &gammas, &b_minus);
            let exp_minus = expected_cut(graph, &sim_minus);
            
            betas[i] += learning_rate * (exp_plus - exp_minus) / (2.0 * epsilon);
        }
    }
    
    (best_gammas, best_betas, best_expected)
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     QAOA Example: MaxCut Problem                                 ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Problem: Find maximum cut in a graph");
    println!("  Method:  Quantum Approximate Optimization Algorithm (QAOA)");
    println!();

    // Test on triangle graph
    let graph = Graph::triangle();
    let (optimal_bs, optimal_cut) = graph.max_cut_brute_force();
    
    println!("═══════════════════════════════════════════════════════════════════");
    println!("GRAPH: Triangle (3 vertices, 3 edges)");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("      0");
    println!("     / \\");
    println!("    /   \\");
    println!("   1─────2");
    println!();
    println!("  Optimal MaxCut: {} edges (bitstring: {:03b})", optimal_cut, optimal_bs);
    
    // Run QAOA with different depths
    for p in 1..=3 {
        let (gammas, betas, exp_cut) = optimize_qaoa(&graph, p, 100);
        
        println!("\n  QAOA p={}: ⟨C⟩ = {:.4} (optimal = {})", p, exp_cut, optimal_cut);
        println!("    γ = {:?}", gammas.iter().map(|x| format!("{:.3}", x)).collect::<Vec<_>>());
        println!("    β = {:?}", betas.iter().map(|x| format!("{:.3}", x)).collect::<Vec<_>>());
        
        // Sample solutions
        let sim = run_qaoa(&graph, &gammas, &betas);
        let probs = sim.probabilities();
        
        println!("    Top solutions:");
        let mut indexed: Vec<_> = probs.iter().enumerate().collect();
        indexed.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
        
        for (bs, prob) in indexed.iter().take(3) {
            let cut = graph.cut_value(*bs);
            println!("      |{:03b}⟩: {:.1}% (cut={})", bs, *prob * 100.0, cut);
        }
    }

    // Test on square graph
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("GRAPH: Square (4 vertices, 4 edges)");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    let graph = Graph::square();
    let (optimal_bs, optimal_cut) = graph.max_cut_brute_force();
    
    println!("   0───1");
    println!("   │   │");
    println!("   3───2");
    println!();
    println!("  Optimal MaxCut: {} edges (bitstring: {:04b})", optimal_cut, optimal_bs);
    
    let (gammas, betas, exp_cut) = optimize_qaoa(&graph, 2, 100);
    println!("\n  QAOA p=2: ⟨C⟩ = {:.4} (optimal = {})", exp_cut, optimal_cut);
    
    let sim = run_qaoa(&graph, &gammas, &betas);
    let probs = sim.probabilities();
    
    println!("    Top solutions:");
    let mut indexed: Vec<_> = probs.iter().enumerate().collect();
    indexed.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
    
    for (bs, prob) in indexed.iter().take(4) {
        let cut = graph.cut_value(*bs);
        let optimal_marker = if cut == optimal_cut { " ★" } else { "" };
        println!("      |{:04b}⟩: {:.1}% (cut={}){}", bs, *prob * 100.0, cut, optimal_marker);
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("SUMMARY");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  QAOA successfully finds approximate solutions to MaxCut.");
    println!("  Key observations:");
    println!();
    println!("    1. Higher p (more layers) → better approximation");
    println!("    2. Optimal solutions have highest probability");
    println!("    3. Classical optimization finds good γ, β parameters");
    println!();
    println!("  QAOA is a hybrid quantum-classical algorithm:");
    println!("    - Quantum: Prepares superposition, applies cost/mixer unitaries");
    println!("    - Classical: Optimizes variational parameters");
    println!();
}
