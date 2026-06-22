//! Experiment 3: Phase Diagram Exploration
//!
//! Searching for the region where:
//!   Synchronization ≈ Differentiation ≈ Correlation
//!   AND Quantum Score is maximum
//!
//! If we find such a region, we have computational evidence that:
//!   "Qubits are an emergent phase of relational dynamics with memory"
//!
//! The Relational Equilibrium Principle:
//!   A system develops emergent quantum properties when it simultaneously maintains:
//!   1. Sufficient PERSISTENCE to conserve structure
//!   2. Sufficient DIFFERENTIATION to preserve information
//!   3. Sufficient CORRELATION to allow global coherence
//!   None of the three can completely dominate.

use qspace_emergence::phase_diagram::{
    explore_phase_diagram, PhasePoint, PhaseConfig, PhaseDiagramSubstrate,
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 3: Phase Diagram Exploration                      ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("THE RELATIONAL EQUILIBRIUM PRINCIPLE");
    println!("────────────────────────────────────────────────────────────────────");
    println!();
    println!("  A system develops emergent quantum properties when it");
    println!("  simultaneously maintains:");
    println!();
    println!("    1. Sufficient PERSISTENCE to conserve structure");
    println!("    2. Sufficient DIFFERENTIATION to preserve information");
    println!("    3. Sufficient CORRELATION to allow global coherence");
    println!();
    println!("  None of the three can completely dominate.");
    println!();
    println!("  If we find a region where Quantum Score is maximum AND");
    println!("  Sync ≈ Diff ≈ Corr, then:");
    println!();
    println!("    'Qubits are an emergent phase of relational dynamics with memory'");
    println!();

    println!("═══════════════════════════════════════════════════════════════════");
    println!("PHASE 1: Random Exploration (1000 configurations)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let results = explore_phase_diagram(1000, 40, 0.15, 300);

    // Find best quantum score
    let best = results.iter()
        .max_by(|a, b| a.quantum_score.partial_cmp(&b.quantum_score).unwrap())
        .unwrap();

    println!("  Explored 1000 random configurations\n");

    // Analyze distribution
    let high_quantum: Vec<&PhasePoint> = results.iter()
        .filter(|p| p.quantum_score > 0.3)
        .collect();

    let balanced: Vec<&PhasePoint> = results.iter()
        .filter(|p| {
            let mean = (p.sync + p.diff + p.corr) / 3.0;
            let balance = (p.sync - mean).abs() + (p.diff - mean).abs() + (p.corr - mean).abs();
            balance < 0.3
        })
        .collect();

    let high_and_balanced: Vec<&PhasePoint> = results.iter()
        .filter(|p| {
            let mean = (p.sync + p.diff + p.corr) / 3.0;
            let balance = (p.sync - mean).abs() + (p.diff - mean).abs() + (p.corr - mean).abs();
            p.quantum_score > 0.3 && balance < 0.3
        })
        .collect();

    println!("  Distribution:");
    println!("    High quantum score (>0.3): {} ({:.1}%)", 
        high_quantum.len(), 
        100.0 * high_quantum.len() as f64 / results.len() as f64);
    println!("    Balanced (sync≈diff≈corr): {} ({:.1}%)",
        balanced.len(),
        100.0 * balanced.len() as f64 / results.len() as f64);
    println!("    High AND balanced: {} ({:.1}%)",
        high_and_balanced.len(),
        100.0 * high_and_balanced.len() as f64 / results.len() as f64);

    println!("\n  Best configuration found:");
    println!("    Quantum Score: {:.4}", best.quantum_score);
    println!("    Sync: {:.4}", best.sync);
    println!("    Diff: {:.4}", best.diff);
    println!("    Corr: {:.4}", best.corr);
    println!("    Config: coupling={:.3}, decay={:.4}, noise={:.4}",
        best.config.resonance_coupling,
        best.config.decay_rate,
        best.config.noise);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 2: Focused Search Around Best Configuration");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Search around the best configuration
    let mut focused_results = Vec::new();
    let base = &best.config;

    for coupling_mult in [0.5, 0.75, 1.0, 1.25, 1.5] {
        for decay_mult in [0.5, 0.75, 1.0, 1.25, 1.5] {
            for noise_mult in [0.5, 0.75, 1.0, 1.25, 1.5] {
                let config = PhaseConfig {
                    resonance_coupling: (base.resonance_coupling * coupling_mult).clamp(0.01, 0.5),
                    decay_rate: (base.decay_rate * decay_mult).clamp(0.001, 0.1),
                    noise: (base.noise * noise_mult).clamp(0.001, 0.1),
                };

                let mut substrate = PhaseDiagramSubstrate::new(40, 0.15, config.clone());

                let paths = vec![
                    vec![0, 1, 2, 3, 4],
                    vec![0, 1, 5, 6],
                    vec![10, 11, 12, 13],
                    vec![4, 6, 13],
                ];

                for step in 0..300 {
                    if step % 10 == 0 {
                        for path in &paths {
                            substrate.activate_path(path, 0.05);
                        }
                    }
                    substrate.evolve(0.01);
                }

                let (sync, diff, corr, quantum) = substrate.measure();
                focused_results.push(PhasePoint {
                    sync,
                    diff,
                    corr,
                    quantum_score: quantum,
                    config,
                });
            }
        }
    }

    let focused_best = focused_results.iter()
        .max_by(|a, b| a.quantum_score.partial_cmp(&b.quantum_score).unwrap())
        .unwrap();

    println!("  Explored {} focused configurations\n", focused_results.len());
    println!("  Best focused configuration:");
    println!("    Quantum Score: {:.4}", focused_best.quantum_score);
    println!("    Sync: {:.4}", focused_best.sync);
    println!("    Diff: {:.4}", focused_best.diff);
    println!("    Corr: {:.4}", focused_best.corr);

    let mean = (focused_best.sync + focused_best.diff + focused_best.corr) / 3.0;
    let balance = (focused_best.sync - mean).abs() 
        + (focused_best.diff - mean).abs() 
        + (focused_best.corr - mean).abs();

    println!("    Balance score: {:.4} (lower is better)", balance);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 3: Deep Analysis of Critical Region");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Run the best configuration multiple times for statistics
    let mut quantum_scores = Vec::new();
    let mut sync_values = Vec::new();
    let mut diff_values = Vec::new();
    let mut corr_values = Vec::new();

    println!("  Running 20 trials with best configuration...\n");

    for trial in 0..20 {
        let mut substrate = PhaseDiagramSubstrate::new(
            40, 0.15, focused_best.config.clone()
        );

        let paths = vec![
            vec![0, 1, 2, 3, 4],
            vec![0, 1, 5, 6],
            vec![10, 11, 12, 13],
            vec![4, 6, 13],
        ];

        for step in 0..300 {
            if step % 10 == 0 {
                for path in &paths {
                    substrate.activate_path(path, 0.05);
                }
            }
            substrate.evolve(0.01);
        }

        let (sync, diff, corr, quantum) = substrate.measure();
        quantum_scores.push(quantum);
        sync_values.push(sync);
        diff_values.push(diff);
        corr_values.push(corr);

        if trial < 5 {
            println!("    Trial {}: Q={:.4}, S={:.4}, D={:.4}, C={:.4}",
                trial + 1, quantum, sync, diff, corr);
        }
    }

    println!("    ...");

    let avg_quantum = quantum_scores.iter().sum::<f64>() / quantum_scores.len() as f64;
    let avg_sync = sync_values.iter().sum::<f64>() / sync_values.len() as f64;
    let avg_diff = diff_values.iter().sum::<f64>() / diff_values.len() as f64;
    let avg_corr = corr_values.iter().sum::<f64>() / corr_values.len() as f64;

    let std_quantum = (quantum_scores.iter()
        .map(|q| (q - avg_quantum).powi(2))
        .sum::<f64>() / quantum_scores.len() as f64).sqrt();

    println!("\n  Statistics over 20 trials:");
    println!("    Quantum Score: {:.4} ± {:.4}", avg_quantum, std_quantum);
    println!("    Sync:          {:.4}", avg_sync);
    println!("    Diff:          {:.4}", avg_diff);
    println!("    Corr:          {:.4}", avg_corr);

    let avg_mean = (avg_sync + avg_diff + avg_corr) / 3.0;
    let avg_balance = (avg_sync - avg_mean).abs() 
        + (avg_diff - avg_mean).abs() 
        + (avg_corr - avg_mean).abs();

    println!("    Balance:       {:.4}", avg_balance);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Check if we found the critical region
    let is_reproducible = std_quantum < 0.1;
    let is_high_quantum = avg_quantum > 0.25;
    let is_balanced = avg_balance < 0.4;
    let has_correlation = avg_corr > 0.2;

    println!("  Criteria for 'Quantum Emergence Region':");
    println!();
    println!("    Reproducible (std < 0.1):     {} (std={:.4})",
        if is_reproducible { "✓" } else { "○" }, std_quantum);
    println!("    High quantum score (>0.25):   {} (Q={:.4})",
        if is_high_quantum { "✓" } else { "○" }, avg_quantum);
    println!("    Balanced (balance < 0.4):     {} (bal={:.4})",
        if is_balanced { "✓" } else { "○" }, avg_balance);
    println!("    Has correlation (>0.2):       {} (corr={:.4})",
        if has_correlation { "✓" } else { "○" }, avg_corr);

    let criteria_met = [is_reproducible, is_high_quantum, is_balanced, has_correlation]
        .iter().filter(|&&x| x).count();

    println!("\n    Criteria met: {}/4", criteria_met);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("CONCLUSION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if criteria_met >= 3 {
        println!("  🎯 QUANTUM EMERGENCE REGION FOUND!");
        println!();
        println!("  The results suggest that quantum-like behavior emerges in a");
        println!("  specific region of parameter space where:");
        println!();
        println!("    • Synchronization, Differentiation, and Correlation are balanced");
        println!("    • None of the three dominates completely");
        println!("    • The system maintains both structure AND information");
        println!();
        println!("  This supports the hypothesis:");
        println!();
        println!("    'QUBITS ARE AN EMERGENT PHASE OF RELATIONAL DYNAMICS WITH MEMORY'");
        println!();
        println!("  The 'conceptual atom' is not a qubit, but a relation that");
        println!("  preserves compressed memory of its interaction history.");
    } else if criteria_met >= 2 {
        println!("  ⚠️  PARTIAL EVIDENCE");
        println!();
        println!("  Some features of quantum emergence detected, but not all criteria met.");
        println!("  Further exploration needed with different parameters or longer evolution.");
    } else {
        println!("  ❌ QUANTUM EMERGENCE NOT DETECTED");
        println!();
        println!("  The current parameter space does not show clear quantum emergence.");
        println!("  Consider: different topologies, longer evolution, or refined metrics.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE KEY INSIGHT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  The tension discovered:");
    println!();
    println!("    Too much order (sync):        → No information");
    println!("    Too much disorder (diff):     → No structure");
    println!("    Too much correlation:         → Collapse of diversity");
    println!();
    println!("  The critical point is where all three coexist.");
    println!();
    println!("  This resembles:");
    println!("    • Self-organized criticality (Bak)");
    println!("    • Edge of chaos (Kauffman)");
    println!("    • Phase transitions (statistical physics)");
    println!();
    println!("  Perhaps quantum mechanics IS the physics of this critical point.");
    println!();
}
