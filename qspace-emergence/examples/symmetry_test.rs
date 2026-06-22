//! Experiment 8: Spontaneous Symmetry Breaking
//!
//! Can a microscopic difference self-amplify into macroscopic structure?
//!
//! A) Perfectly Uniform - No initial differences at all
//! B) Microscopic Perturbation - One tiny difference (0.0001)
//!
//! If B develops rich structure from almost nothing,
//! we're observing the most fundamental process:
//! "The capacity to generate differences"

use qspace_emergence::symmetry_breaking::{
    SymmetrySubstrate, SymmetryConfig, SymmetryMetrics
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 8: Spontaneous Symmetry Breaking                  ║");
    println!("║     Can differences self-amplify?                                ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  The deepest question: Is DIFFERENCE the fundamental ingredient?\n");

    println!("  Two universes:");
    println!("    A) Perfectly Uniform - All potentials identical");
    println!("    B) Microscopic Noise - Perturbation of 0.0001\n");

    println!("  If B develops structure from almost nothing,");
    println!("  we're observing spontaneous symmetry breaking.\n");

    let n_trials = 10;
    let n_inter = 40;
    let prob = 0.2;
    let steps = 500;  // Longer evolution to see amplification

    println!("═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE A: Perfectly Uniform (no differences)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let mut a_metrics: Vec<SymmetryMetrics> = Vec::new();
    
    for t in 0..n_trials {
        let mut sub = SymmetrySubstrate::new_uniform(n_inter, prob, SymmetryConfig::default());
        
        let initial = sub.measure();
        
        for _ in 0..steps {
            sub.evolve(0.01);
        }
        
        let final_m = sub.measure();
        a_metrics.push(final_m.clone());
        
        if t < 3 {
            println!("    Trial {}: Initial spread={:.6} → Final spread={:.6}", 
                t+1, initial.spread, final_m.spread);
            println!("             Symmetry Breaking: {:.6}", final_m.symmetry_breaking);
        }
    }
    println!("    ...\n");

    let avg = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let avg_a_spread = avg(&a_metrics.iter().map(|m| m.spread).collect::<Vec<_>>());
    let avg_a_sb = avg(&a_metrics.iter().map(|m| m.symmetry_breaking).collect::<Vec<_>>());
    let avg_a_q = avg(&a_metrics.iter().map(|m| m.quantum_score).collect::<Vec<_>>());

    println!("  UNIFORM Results:");
    println!("    Avg Final Spread:      {:.6}", avg_a_spread);
    println!("    Avg Symmetry Breaking: {:.6}", avg_a_sb);
    println!("    Avg Quantum Score:     {:.6}", avg_a_q);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE B: Microscopic Perturbation (0.0001)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let perturbation = 0.0001;
    let mut b_metrics: Vec<SymmetryMetrics> = Vec::new();
    
    for t in 0..n_trials {
        let mut sub = SymmetrySubstrate::new_perturbed(
            n_inter, prob, SymmetryConfig::default(), perturbation
        );
        
        let initial = sub.measure();
        
        for _ in 0..steps {
            sub.evolve(0.01);
        }
        
        let final_m = sub.measure();
        b_metrics.push(final_m.clone());
        
        if t < 3 {
            println!("    Trial {}: Initial spread={:.6} → Final spread={:.6}", 
                t+1, initial.spread, final_m.spread);
            println!("             Symmetry Breaking: {:.6}", final_m.symmetry_breaking);
        }
    }
    println!("    ...\n");

    let avg_b_spread = avg(&b_metrics.iter().map(|m| m.spread).collect::<Vec<_>>());
    let avg_b_sb = avg(&b_metrics.iter().map(|m| m.symmetry_breaking).collect::<Vec<_>>());
    let avg_b_q = avg(&b_metrics.iter().map(|m| m.quantum_score).collect::<Vec<_>>());

    println!("  PERTURBED Results:");
    println!("    Avg Final Spread:      {:.6}", avg_b_spread);
    println!("    Avg Symmetry Breaking: {:.6}", avg_b_sb);
    println!("    Avg Quantum Score:     {:.6}", avg_b_q);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE C: Larger Perturbation (0.01) for comparison");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let perturbation_c = 0.01;
    let mut c_metrics: Vec<SymmetryMetrics> = Vec::new();
    
    for t in 0..n_trials {
        let mut sub = SymmetrySubstrate::new_perturbed(
            n_inter, prob, SymmetryConfig::default(), perturbation_c
        );
        
        let initial = sub.measure();
        
        for _ in 0..steps {
            sub.evolve(0.01);
        }
        
        let final_m = sub.measure();
        c_metrics.push(final_m.clone());
        
        if t < 3 {
            println!("    Trial {}: Initial spread={:.6} → Final spread={:.6}", 
                t+1, initial.spread, final_m.spread);
            println!("             Symmetry Breaking: {:.6}", final_m.symmetry_breaking);
        }
    }
    println!("    ...\n");

    let avg_c_spread = avg(&c_metrics.iter().map(|m| m.spread).collect::<Vec<_>>());
    let avg_c_sb = avg(&c_metrics.iter().map(|m| m.symmetry_breaking).collect::<Vec<_>>());
    let avg_c_q = avg(&c_metrics.iter().map(|m| m.quantum_score).collect::<Vec<_>>());

    println!("  LARGER PERTURBATION Results:");
    println!("    Avg Final Spread:      {:.6}", avg_c_spread);
    println!("    Avg Symmetry Breaking: {:.6}", avg_c_sb);
    println!("    Avg Quantum Score:     {:.6}", avg_c_q);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARATIVE ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────────┬────────────┬────────────┬────────────┐");
    println!("  │ Metric              │  Uniform   │  ε=0.0001  │  ε=0.01    │");
    println!("  ├─────────────────────┼────────────┼────────────┼────────────┤");
    println!("  │ Final Spread        │  {:.6}  │  {:.6}  │  {:.6}  │", avg_a_spread, avg_b_spread, avg_c_spread);
    println!("  │ Symmetry Breaking   │  {:.6}  │  {:.6}  │  {:.6}  │", avg_a_sb, avg_b_sb, avg_c_sb);
    println!("  │ Quantum Score       │  {:.6}  │  {:.6}  │  {:.6}  │", avg_a_q, avg_b_q, avg_c_q);
    println!("  └─────────────────────┴────────────┴────────────┴────────────┘");

    // Amplification factor
    let amplification = if avg_a_spread > 0.0 && avg_b_spread > 0.0 {
        avg_b_spread / perturbation
    } else {
        0.0
    };

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Initial perturbation: {}", perturbation);
    println!("  Final spread:         {:.6}", avg_b_spread);
    println!("  Amplification factor: {:.1}x", amplification);

    if avg_b_spread > perturbation * 10.0 {
        println!("\n  ✓ SPONTANEOUS SYMMETRY BREAKING CONFIRMED!");
        println!();
        println!("  A microscopic difference ({}) amplified into", perturbation);
        println!("  macroscopic structure (spread = {:.6})", avg_b_spread);
        println!();
        println!("  This suggests the fundamental ingredient is:");
        println!();
        println!("    THE CAPACITY TO GENERATE AND AMPLIFY DIFFERENCES");
        println!();
        println!("  Not information. Not memory. Not even interaction.");
        println!("  Just: the ability to distinguish and amplify distinctions.");
    } else if avg_b_spread > avg_a_spread * 2.0 {
        println!("\n  ⚠ PARTIAL AMPLIFICATION");
        println!();
        println!("  Some amplification occurred but not dramatic.");
        println!("  The perturbation grew but didn't explode.");
    } else {
        println!("\n  ○ NO SIGNIFICANT AMPLIFICATION");
        println!();
        println!("  The system remained near uniform.");
        println!("  Differences did not self-amplify.");
    }

    if avg_a_spread > 0.001 {
        println!("\n  INTERESTING: Even the uniform system developed some spread!");
        println!("  This might be numerical noise or intrinsic instability.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE DEEPEST CHAIN");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  If differences self-amplify, the chain becomes:");
    println!();
    println!("    POTENTIAL (undifferentiated)");
    println!("         ↓");
    println!("    MICROSCOPIC DIFFERENCE (seed)");
    println!("         ↓");
    println!("    AMPLIFICATION (through interaction)");
    println!("         ↓");
    println!("    MACROSCOPIC STRUCTURE");
    println!("         ↓");
    println!("    INFORMATION");
    println!("         ↓");
    println!("    CORRELATION");
    println!("         ↓");
    println!("    COHERENCE");
    println!("         ↓");
    println!("    QUANTUM-LIKE BEHAVIOR");
    println!();
    println!("  The only true primitive might be:");
    println!();
    println!("    DISTINCTION");
    println!();
    println!("  Or more precisely:");
    println!();
    println!("    'The capacity to be different and to amplify that difference'");
    println!();
    println!("  This is remarkably close to fundamental ideas in:");
    println!("    - Information theory (bit = distinction)");
    println!("    - Cybernetics (difference that makes a difference)");
    println!("    - Physics (symmetry breaking)");
    println!("    - Category theory (morphism = distinction)");
    println!();
}
