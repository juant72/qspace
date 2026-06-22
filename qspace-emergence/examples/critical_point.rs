//! Experiment 2: The Critical Point
//!
//! Searching for the region where:
//! - Patterns persist
//! - Differentiation is maintained
//! - Non-trivial correlations develop
//!
//! Hypothesis: Quantum-like behavior emerges at the critical point where
//! Order ≈ Differentiation AND long-range correlations appear.
//!
//! This is analogous to:
//! - Self-organized criticality (Bak)
//! - Edge of chaos (Kauffman)
//! - Phase transitions (statistical physics)

use qspace_emergence::emergence_chain::{EmergenceChain, ChainConfig, EmergenceChainMetrics};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 2: Searching for the Critical Point               ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("The Complete Emergence Chain:");
    println!();
    println!("  Relación (con Historia)  ← The 'conceptual atom'");
    println!("      ↓");
    println!("  Resonancia");
    println!("      ↓");
    println!("  Persistencia");
    println!("      ↓");
    println!("  Diferenciación");
    println!("      ↓");
    println!("  Información");
    println!("      ↓");
    println!("  Correlación              ← KEY: not just information, but CORRELATED information");
    println!("      ↓");
    println!("  Coherencia");
    println!("      ↓");
    println!("  ¿Fenómeno Cuántico?");
    println!();

    println!("Hypothesis: Quantum-like behavior emerges where:");
    println!("  • Order ≈ Differentiation");
    println!("  • Long-range correlations appear");
    println!("  • Coherent structures form");
    println!();

    // Create emergence chain
    let mut chain = EmergenceChain::new(50, 0.15);

    println!("═══════════════════════════════════════════════════════════════════");
    println!("PHASE 1: Building History (Memory Formation)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Create multiple interacting pathways
    let paths = vec![
        vec![0, 1, 2, 3, 4, 5],
        vec![0, 1, 6, 7, 8],
        vec![10, 11, 12, 13, 14],
        vec![10, 11, 15, 16],
        vec![20, 21, 22, 23],
        vec![5, 8, 14, 23],  // Cross-linking path
    ];

    println!("  Creating interacting pathways to build correlated memories...\n");

    for epoch in 0..10 {
        // Activate paths with varying strengths
        for (i, path) in paths.iter().enumerate() {
            let strength = 0.05 + 0.02 * ((epoch + i) as f64 * 0.3).sin().abs();
            chain.activate_path(path, strength);
        }

        // Evolve
        for _ in 0..50 {
            chain.evolve(0.01);
        }

        let m = chain.metrics();
        println!(
            "  Epoch {}: memory={}/{}, persist={:.3}, diff={:.4}, corr_pairs={}",
            epoch + 1,
            m.n_with_memory,
            m.n_relations,
            m.avg_persistence,
            m.differentiation,
            m.n_correlated_pairs
        );
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 2: Searching for Critical Point");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Looking for the balance point where:");
    println!("    • Sync order (order) ≈ Differentiation");
    println!("    • Long-range correlations > 0");
    println!("    • Coherent fraction > 0");
    println!();

    let mut best_balance = f64::MAX;
    let mut best_metrics: Option<EmergenceChainMetrics> = None;
    let mut best_time = 0.0;

    for iteration in 0..20 {
        // Continue evolution
        for _ in 0..25 {
            chain.evolve(0.01);
        }

        // Occasionally reinforce paths to maintain activity
        if iteration % 3 == 0 {
            for path in &paths {
                chain.activate_path(path, 0.02);
            }
        }

        let m = chain.metrics();

        // Calculate balance: how close is order to differentiation?
        let balance = (m.sync_order - m.differentiation).abs();

        // Check if this is a critical point candidate
        let is_critical = m.long_range_correlation > 0.0 
            && m.coherent_fraction > 0.0
            && m.differentiation > 0.01;

        let marker = if is_critical && balance < best_balance {
            best_balance = balance;
            best_metrics = Some(m.clone());
            best_time = chain.time();
            " ← CANDIDATE"
        } else if is_critical {
            " *"
        } else {
            ""
        };

        println!(
            "  t={:.1}: order={:.3}, diff={:.4}, balance={:.4}, LR_corr={:.3}, coherent={:.2}%{}",
            chain.time(),
            m.sync_order,
            m.differentiation,
            balance,
            m.long_range_correlation,
            m.coherent_fraction * 100.0,
            marker
        );
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 3: Analysis of Critical Point");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if let Some(m) = best_metrics {
        println!("  Best critical point found at t={:.1}:\n", best_time);

        println!("  LEVEL 1 - Relations with History:");
        println!("    Relations: {}", m.n_relations);
        println!("    With memory: {} ({:.1}%)", m.n_with_memory, 
            100.0 * m.n_with_memory as f64 / m.n_relations as f64);
        println!("    Avg history: {:.1} steps", m.avg_history_length);

        println!("\n  LEVEL 2 - Resonance:");
        println!("    Sync order: {:.4}", m.sync_order);
        println!("    Sync clusters: {}", m.n_sync_clusters);

        println!("\n  LEVEL 3 - Persistence:");
        println!("    Avg persistence: {:.4}", m.avg_persistence);
        println!("    Persistent relations: {}", m.n_persistent);

        println!("\n  LEVEL 4 - Differentiation:");
        println!("    Differentiation: {:.4}", m.differentiation);
        println!("    Strength variance: {:.4}", m.strength_variance);

        println!("\n  LEVEL 5 - Information:");
        println!("    Information bits: {:.2}", m.information_bits);
        println!("    Structural entropy: {:.4}", m.structural_entropy);

        println!("\n  LEVEL 6 - Correlation:");
        println!("    Correlated pairs: {}", m.n_correlated_pairs);
        println!("    Avg correlation: {:.4}", m.avg_correlation);
        println!("    Long-range correlation: {:.4}", m.long_range_correlation);

        println!("\n  LEVEL 7 - Coherence:");
        println!("    Coherence: {:.4}", m.coherence);
        println!("    Coherent fraction: {:.2}%", m.coherent_fraction * 100.0);

        println!("\n  LEVEL 8 - Quantum-like:");
        println!("    Quantum score: {:.4}", m.quantum_score);
        println!("    Superposition index: {:.4}", m.superposition_index);
        println!("    Interference visibility: {:.4}", m.interference_visibility);

        // Evaluate critical point quality
        println!("\n  ─────────────────────────────────────────────────────────────");
        println!("  CRITICAL POINT EVALUATION:");
        println!("  ─────────────────────────────────────────────────────────────\n");

        let order_diff_balance = (m.sync_order - m.differentiation).abs();
        let has_long_range = m.long_range_correlation > 0.1;
        let has_coherence = m.coherent_fraction > 0.05;
        let has_memory = m.n_with_memory as f64 / m.n_relations as f64 > 0.5;

        println!("    Order ≈ Differentiation: {} (balance={:.4})",
            if order_diff_balance < 0.1 { "✓" } else { "○" },
            order_diff_balance);
        println!("    Long-range correlations: {} (LR={:.4})",
            if has_long_range { "✓" } else { "○" },
            m.long_range_correlation);
        println!("    Coherent structures: {} ({:.1}%)",
            if has_coherence { "✓" } else { "○" },
            m.coherent_fraction * 100.0);
        println!("    Memory preserved: {} ({:.1}%)",
            if has_memory { "✓" } else { "○" },
            100.0 * m.n_with_memory as f64 / m.n_relations as f64);

        let critical_score = 
            (if order_diff_balance < 0.1 { 1.0 } else { 0.0 })
            + (if has_long_range { 1.0 } else { 0.0 })
            + (if has_coherence { 1.0 } else { 0.0 })
            + (if has_memory { 1.0 } else { 0.0 });

        println!("\n    Critical point score: {}/4", critical_score as i32);

        if critical_score >= 3.0 {
            println!("\n  🎯 CRITICAL POINT FOUND!");
            println!();
            println!("  This region exhibits:");
            println!("    • Balance between order and differentiation");
            println!("    • Non-trivial long-range correlations");
            println!("    • Coherent structures");
            println!("    • Preserved memory");
            println!();
            println!("  This is where quantum-like behavior might emerge!");
        } else if critical_score >= 2.0 {
            println!("\n  ⚠️  NEAR CRITICAL POINT");
            println!("  Some critical features present, but not all.");
        } else {
            println!("\n  ❌ NOT AT CRITICAL POINT");
            println!("  Need to tune parameters or evolve longer.");
        }
    } else {
        println!("  No critical point candidates found.");
        println!("  Try: longer evolution, different parameters, more paths.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("KEY INSIGHT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  The 'conceptual atom' of QSpace is not just a relation.");
    println!();
    println!("  It is: A RELATION THAT PRESERVES MEMORY OF PREVIOUS INTERACTIONS");
    println!();
    println!("  Because:");
    println!("    • Without history → no persistence");
    println!("    • Without persistence → no differentiation");
    println!("    • Without differentiation → no information");
    println!("    • Without information → nothing evolves toward complexity");
    println!();
    println!("  And critically:");
    println!("    • Information alone is not enough");
    println!("    • We need CORRELATED information");
    println!("    • Quantum physics lives where structure, uncertainty,");
    println!("      correlation, and coherence coexist");
    println!();
}
