//! Experiment 4: Falsification Tests
//!
//! "The most dangerous moment in science is when a hypothesis fits too well
//!  within its own framework."
//!
//! Now we try to DESTROY the theory.
//!
//! Tests:
//! 1. Remove EXPECTATION - Does quantum_score collapse?
//! 2. Remove MEMORY entirely - Do long-range correlations disappear?
//! 3. Compare all three: Full Memory vs No Expectation vs Memoryless
//!
//! If memory is truly CAUSAL (not incidental), removing it should break everything.

use qspace_emergence::falsification::{
    FalsificationConfig, SubstrateNoExpectation, MemorylessSubstrate,
};
use qspace_emergence::phase_diagram::{PhaseDiagramSubstrate, PhaseConfig};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 4: Falsification Tests                            ║");
    println!("║     Attempting to DESTROY the theory                             ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  \"The most dangerous moment in science is when a hypothesis");
    println!("   fits too well within its own framework.\"\n");

    println!("  We will test three variants:");
    println!("    A) FULL MEMORY (baseline) - MemorySignature with expectation");
    println!("    B) NO EXPECTATION - Memory without predictive capacity");
    println!("    C) MEMORYLESS - No memory at all\n");

    println!("  If memory is CAUSAL, removing it should break:");
    println!("    - Long-range correlations");
    println!("    - Coherence");
    println!("    - Quantum score\n");

    let n_trials = 20;
    let n_intersections = 40;
    let connection_prob = 0.15;
    let evolution_steps = 300;

    let paths = vec![
        vec![0u64, 1, 2, 3, 4],
        vec![0, 1, 5, 6],
        vec![10, 11, 12, 13],
        vec![4, 6, 13],
    ];

    println!("═══════════════════════════════════════════════════════════════════");
    println!("TEST A: Full Memory (Baseline)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let mut full_quantum = Vec::new();
    let mut full_corr = Vec::new();
    let mut full_sync = Vec::new();
    let mut full_diff = Vec::new();

    for trial in 0..n_trials {
        let config = PhaseConfig {
            resonance_coupling: 0.183,
            decay_rate: 0.0967,
            noise: 0.0123,
        };

        let mut substrate = PhaseDiagramSubstrate::new(
            n_intersections, connection_prob, config
        );

        for step in 0..evolution_steps {
            if step % 10 == 0 {
                for path in &paths {
                    substrate.activate_path(path, 0.05);
                }
            }
            substrate.evolve(0.01);
        }

        let (sync, diff, corr, quantum) = substrate.measure();
        full_quantum.push(quantum);
        full_corr.push(corr);
        full_sync.push(sync);
        full_diff.push(diff);

        if trial < 3 {
            println!("    Trial {}: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}",
                trial + 1, quantum, corr, sync, diff);
        }
    }

    let avg_full_q = full_quantum.iter().sum::<f64>() / n_trials as f64;
    let avg_full_c = full_corr.iter().sum::<f64>() / n_trials as f64;
    let avg_full_s = full_sync.iter().sum::<f64>() / n_trials as f64;
    let avg_full_d = full_diff.iter().sum::<f64>() / n_trials as f64;
    let std_full_q = (full_quantum.iter().map(|q| (q - avg_full_q).powi(2)).sum::<f64>() / n_trials as f64).sqrt();

    println!("    ...");
    println!("\n  FULL MEMORY Results ({} trials):", n_trials);
    println!("    Quantum Score:     {:.4} ± {:.4}", avg_full_q, std_full_q);
    println!("    Long-Range Corr:   {:.4}", avg_full_c);
    println!("    Sync:              {:.4}", avg_full_s);
    println!("    Diff:              {:.4}", avg_full_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST B: No Expectation (Memory without prediction)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let mut noexp_quantum = Vec::new();
    let mut noexp_corr = Vec::new();
    let mut noexp_sync = Vec::new();
    let mut noexp_diff = Vec::new();

    for trial in 0..n_trials {
        let config = FalsificationConfig::default();

        let mut substrate = SubstrateNoExpectation::new(
            n_intersections, connection_prob, config
        );

        for step in 0..evolution_steps {
            if step % 10 == 0 {
                for path in &paths {
                    substrate.activate_path(path, 0.05);
                }
            }
            substrate.evolve(0.01);
        }

        let (sync, diff, corr, quantum) = substrate.measure();
        noexp_quantum.push(quantum);
        noexp_corr.push(corr);
        noexp_sync.push(sync);
        noexp_diff.push(diff);

        if trial < 3 {
            println!("    Trial {}: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}",
                trial + 1, quantum, corr, sync, diff);
        }
    }

    let avg_noexp_q = noexp_quantum.iter().sum::<f64>() / n_trials as f64;
    let avg_noexp_c = noexp_corr.iter().sum::<f64>() / n_trials as f64;
    let avg_noexp_s = noexp_sync.iter().sum::<f64>() / n_trials as f64;
    let avg_noexp_d = noexp_diff.iter().sum::<f64>() / n_trials as f64;
    let std_noexp_q = (noexp_quantum.iter().map(|q| (q - avg_noexp_q).powi(2)).sum::<f64>() / n_trials as f64).sqrt();

    println!("    ...");
    println!("\n  NO EXPECTATION Results ({} trials):", n_trials);
    println!("    Quantum Score:     {:.4} ± {:.4}", avg_noexp_q, std_noexp_q);
    println!("    Long-Range Corr:   {:.4}", avg_noexp_c);
    println!("    Sync:              {:.4}", avg_noexp_s);
    println!("    Diff:              {:.4}", avg_noexp_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST C: Memoryless (No memory at all)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let mut memless_quantum = Vec::new();
    let mut memless_corr = Vec::new();
    let mut memless_sync = Vec::new();
    let mut memless_diff = Vec::new();

    for trial in 0..n_trials {
        let config = FalsificationConfig::default();

        let mut substrate = MemorylessSubstrate::new(
            n_intersections, connection_prob, config
        );

        for step in 0..evolution_steps {
            if step % 10 == 0 {
                for path in &paths {
                    substrate.activate_path(path, 0.05);
                }
            }
            substrate.evolve(0.01);
        }

        let (sync, diff, corr, quantum) = substrate.measure();
        memless_quantum.push(quantum);
        memless_corr.push(corr);
        memless_sync.push(sync);
        memless_diff.push(diff);

        if trial < 3 {
            println!("    Trial {}: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}",
                trial + 1, quantum, corr, sync, diff);
        }
    }

    let avg_memless_q = memless_quantum.iter().sum::<f64>() / n_trials as f64;
    let avg_memless_c = memless_corr.iter().sum::<f64>() / n_trials as f64;
    let avg_memless_s = memless_sync.iter().sum::<f64>() / n_trials as f64;
    let avg_memless_d = memless_diff.iter().sum::<f64>() / n_trials as f64;
    let std_memless_q = (memless_quantum.iter().map(|q| (q - avg_memless_q).powi(2)).sum::<f64>() / n_trials as f64).sqrt();

    println!("    ...");
    println!("\n  MEMORYLESS Results ({} trials):", n_trials);
    println!("    Quantum Score:     {:.4} ± {:.4}", avg_memless_q, std_memless_q);
    println!("    Long-Range Corr:   {:.4}", avg_memless_c);
    println!("    Sync:              {:.4}", avg_memless_s);
    println!("    Diff:              {:.4}", avg_memless_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARATIVE ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────┬────────────┬────────────┬────────────┐");
    println!("  │ Metric          │ Full Mem   │ No Expect  │ Memoryless │");
    println!("  ├─────────────────┼────────────┼────────────┼────────────┤");
    println!("  │ Quantum Score   │   {:.4}   │   {:.4}   │   {:.4}   │", 
        avg_full_q, avg_noexp_q, avg_memless_q);
    println!("  │ Long-Range Corr │   {:.4}   │   {:.4}   │   {:.4}   │",
        avg_full_c, avg_noexp_c, avg_memless_c);
    println!("  │ Sync            │   {:.4}   │   {:.4}   │   {:.4}   │",
        avg_full_s, avg_noexp_s, avg_memless_s);
    println!("  │ Diff            │   {:.4}   │   {:.4}   │   {:.4}   │",
        avg_full_d, avg_noexp_d, avg_memless_d);
    println!("  └─────────────────┴────────────┴────────────┴────────────┘");

    // Calculate drops
    let q_drop_noexp = (avg_full_q - avg_noexp_q) / avg_full_q * 100.0;
    let q_drop_memless = (avg_full_q - avg_memless_q) / avg_full_q * 100.0;
    let c_drop_noexp = (avg_full_c - avg_noexp_c) / avg_full_c * 100.0;
    let c_drop_memless = (avg_full_c - avg_memless_c) / avg_full_c * 100.0;

    println!("\n  Changes relative to Full Memory:");
    println!();
    println!("    Quantum Score:");
    println!("      No Expectation: {:+.1}%", -q_drop_noexp);
    println!("      Memoryless:     {:+.1}%", -q_drop_memless);
    println!();
    println!("    Long-Range Correlation:");
    println!("      No Expectation: {:+.1}%", -c_drop_noexp);
    println!("      Memoryless:     {:+.1}%", -c_drop_memless);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("FALSIFICATION VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let expectation_critical = q_drop_noexp.abs() > 10.0 || c_drop_noexp.abs() > 20.0;
    let memory_critical = q_drop_memless.abs() > 20.0 || c_drop_memless.abs() > 30.0;

    println!("  Is EXPECTATION critical for emergence?");
    if expectation_critical {
        println!("    ✓ YES - Removing expectation significantly affects results");
        println!("      → Predictive capacity is part of the emergence mechanism");
    } else {
        println!("    ○ NO - Results are similar without expectation");
        println!("      → Expectation may be incidental, not causal");
    }

    println!();
    println!("  Is MEMORY critical for emergence?");
    if memory_critical {
        println!("    ✓ YES - Removing memory significantly affects results");
        println!("      → Memory is a CAUSAL ingredient, not implementation detail");
    } else {
        println!("    ○ NO - Results are similar without memory");
        println!("      → Memory may be incidental, not causal");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if memory_critical && expectation_critical {
        println!("  STRONG EVIDENCE:");
        println!("    Both memory AND expectation appear to be causal ingredients.");
        println!("    The theory survives this falsification attempt.");
        println!();
        println!("  The conceptual atom is not just 'relation with memory'.");
        println!("  It is: 'relation with compressed history AND predictive capacity'.");
        println!();
        println!("  This unifies past, present, and future in a single entity.");
    } else if memory_critical && !expectation_critical {
        println!("  PARTIAL EVIDENCE:");
        println!("    Memory is causal, but expectation is not essential.");
        println!();
        println!("  The conceptual atom is: 'relation with compressed history'.");
        println!("  Predictive capacity may emerge from memory, not be fundamental.");
    } else if !memory_critical && expectation_critical {
        println!("  SURPRISING RESULT:");
        println!("    Expectation matters more than memory!");
        println!();
        println!("  This would suggest the fundamental unit is:");
        println!("    'relation with predictive capacity'");
        println!("  and memory is just one way to implement prediction.");
    } else {
        println!("  THEORY FALSIFIED:");
        println!("    Neither memory nor expectation appear to be causal.");
        println!();
        println!("  The emergence observed may be an artifact of:");
        println!("    - The specific dynamics chosen");
        println!("    - The metrics used");
        println!("    - Random correlations");
        println!();
        println!("  Back to the drawing board.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("CONSERVATIVE CONCLUSION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Instead of:");
    println!("    'Quantum mechanics is the physics of the relational critical point'");
    println!();
    println!("  We can now say:");
    println!("    'Experiments suggest that certain analogs of quantum properties");
    println!("     emerge near a critical region where persistence, differentiation,");
    println!("     and correlation coexist.'");
    println!();
    println!("  The strong claim will come later, if at all.");
    println!();
}
