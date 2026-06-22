//! Experiment 9: Critical Point Search
//!
//! Logarithmic sweep to find the phase transition:
//! Where does the system switch from dissipating to amplifying differences?
//!
//! If we find an abrupt transition, we have something profound:
//! "Reality emerges when a space of potentials reaches sufficient
//!  sensitivity to amplify distinctions."

use qspace_emergence::symmetry_breaking::{
    SymmetrySubstrate, SymmetryConfig
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 9: Critical Point Search                          ║");
    println!("║     Finding the phase transition                                 ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Searching for the critical perturbation where:");
    println!("    Below: differences dissipate → uniformity");
    println!("    Above: differences explode → structure\n");

    let perturbations = vec![
        0.00001, 0.00002, 0.00005,
        0.0001, 0.0002, 0.0005,
        0.001, 0.002, 0.005,
        0.01, 0.02, 0.05,
        0.1,
    ];

    let n_trials = 30;
    let n_inter = 40;
    let prob = 0.2;
    let steps = 500;

    println!("  Parameters:");
    println!("    Trials per perturbation: {}", n_trials);
    println!("    Network size: {} nodes", n_inter);
    println!("    Evolution steps: {}\n", steps);

    println!("═══════════════════════════════════════════════════════════════════");
    println!("PHASE DIAGRAM SWEEP");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let mut results: Vec<(f64, f64, f64, f64, f64)> = Vec::new();

    for &eps in &perturbations {
        let mut spreads = Vec::new();
        let mut sb_scores = Vec::new();
        let mut q_scores = Vec::new();
        let mut amplifications = Vec::new();

        for _ in 0..n_trials {
            let mut sub = SymmetrySubstrate::new_perturbed(
                n_inter, prob, SymmetryConfig::default(), eps
            );
            
            let initial = sub.measure();
            let initial_spread = initial.spread;
            
            for _ in 0..steps {
                sub.evolve(0.01);
            }
            
            let final_m = sub.measure();
            spreads.push(final_m.spread);
            sb_scores.push(final_m.symmetry_breaking);
            q_scores.push(final_m.quantum_score);
            
            if initial_spread > 0.0 {
                amplifications.push(final_m.spread / initial_spread);
            }
        }

        let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        let avg_spread = avg(&spreads);
        let avg_sb = avg(&sb_scores);
        let avg_q = avg(&q_scores);
        let avg_amp = avg(&amplifications);

        results.push((eps, avg_spread, avg_sb, avg_q, avg_amp));

        // Visual indicator
        let bar_len = (avg_spread * 50.0).min(50.0) as usize;
        let bar: String = "█".repeat(bar_len);
        
        println!("  ε={:.5} │ Spread={:.4} │ SB={:.4} │ Q={:.4} │ Amp={:.2}x │{}",
            eps, avg_spread, avg_sb, avg_q, avg_amp, bar);
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE TRANSITION ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Find the steepest jump in spread
    let mut max_jump = 0.0;
    let mut critical_idx = 0;
    
    for i in 1..results.len() {
        let jump = results[i].1 - results[i-1].1;
        if jump > max_jump {
            max_jump = jump;
            critical_idx = i;
        }
    }

    let critical_eps = if critical_idx > 0 {
        (results[critical_idx-1].0 + results[critical_idx].0) / 2.0
    } else {
        results[0].0
    };

    println!("  Steepest transition between:");
    println!("    ε = {:.5} (spread = {:.4})", results[critical_idx.saturating_sub(1)].0, results[critical_idx.saturating_sub(1)].1);
    println!("    ε = {:.5} (spread = {:.4})", results[critical_idx].0, results[critical_idx].1);
    println!();
    println!("  Estimated CRITICAL POINT: ε ≈ {:.5}", critical_eps);
    println!("  Jump magnitude: {:.4}", max_jump);

    // Classify the transition
    let is_sharp = max_jump > 0.3;
    let is_gradual = max_jump > 0.1 && max_jump <= 0.3;

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if is_sharp {
        println!("  ✓ SHARP PHASE TRANSITION DETECTED!");
        println!();
        println!("  The system exhibits a critical point at ε ≈ {:.5}", critical_eps);
        println!();
        println!("  Below critical: Differences DISSIPATE");
        println!("  Above critical: Differences AMPLIFY");
        println!();
        println!("  This is analogous to:");
        println!("    - Phase transitions in statistical physics");
        println!("    - Spontaneous symmetry breaking");
        println!("    - Critical phenomena in complex systems");
    } else if is_gradual {
        println!("  ⚠ GRADUAL TRANSITION");
        println!();
        println!("  The transition is smooth, not abrupt.");
        println!("  There may be a crossover region rather than a sharp critical point.");
    } else {
        println!("  ○ NO CLEAR TRANSITION");
        println!();
        println!("  The system shows continuous behavior.");
        println!("  No phase transition detected in this parameter range.");
    }

    // Find where quantum score peaks
    let max_q_idx = results.iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.3.partial_cmp(&b.3).unwrap())
        .map(|(i, _)| i)
        .unwrap_or(0);

    println!("\n  Peak Quantum Score: {:.4} at ε = {:.5}", 
        results[max_q_idx].3, results[max_q_idx].0);

    if (max_q_idx as i32 - critical_idx as i32).abs() <= 2 {
        println!();
        println!("  ★ QUANTUM BEHAVIOR PEAKS NEAR THE CRITICAL POINT!");
        println!();
        println!("  This suggests quantum-like properties emerge");
        println!("  precisely at the edge of the phase transition.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE FUNDAMENTAL HYPOTHESIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Based on all experiments (1-9), the hypothesis becomes:\n");
    println!("  ┌─────────────────────────────────────────────────────────────┐");
    println!("  │                                                             │");
    println!("  │  Quantum-like phenomena do not emerge from fundamental      │");
    println!("  │  objects, but from CRITICAL DYNAMICS where small            │");
    println!("  │  distinctions can amplify, self-organize, and generate      │");
    println!("  │  persistent structures of information, correlation,         │");
    println!("  │  and coherence.                                             │");
    println!("  │                                                             │");
    println!("  │  The only primitives required:                              │");
    println!("  │    1. A space of potentials                                 │");
    println!("  │    2. Interaction between potentials                        │");
    println!("  │    3. A critical threshold for amplification                │");
    println!("  │                                                             │");
    println!("  │  Everything else emerges:                                   │");
    println!("  │    - Constraints                                            │");
    println!("  │    - Differentiation                                        │");
    println!("  │    - Information                                            │");
    println!("  │    - Correlation                                            │");
    println!("  │    - Coherence                                              │");
    println!("  │    - Quantum-like behavior                                  │");
    println!("  │                                                             │");
    println!("  └─────────────────────────────────────────────────────────────┘");
    println!();
    println!("  No qubits. No particles. No space-time. No observers.");
    println!("  Just: Potentials + Interaction + Critical Sensitivity.");
    println!();
}
