//! The First Question: Can Persistent Patterns Emerge?
//!
//! This is the foundational experiment for QSpace-Emergence.
//!
//! We don't try to generate:
//! - Consciousness
//! - Physics
//! - Qubits
//!
//! We try to answer something much simpler:
//!
//! **Can a network of dynamic relations spontaneously produce
//! persistent patterns that survive perturbations?**
//!
//! If NO: The theory is probably wrong.
//! If YES: We have the first ingredient of memory, identity, and stable structures.

use qspace_emergence::relational_substrate::{RelationalSubstrate, SubstrateConfig};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     THE FIRST QUESTION: Can Persistent Patterns Emerge?          ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("Philosophy:");
    println!("  • The RELATION is more fundamental than the object");
    println!("  • 'Nodes' are just intersection points, not real entities");
    println!("  • Information emerges from structural differentiation");
    println!("  • Memory emerges as preferential pathways");
    println!();

    // Create a relational substrate
    let mut substrate = RelationalSubstrate::new(50, 0.15);

    let initial_stats = substrate.statistics();
    println!("Initial State:");
    println!("  Relations: {}", initial_stats.n_relations);
    println!("  Intersections: {}", initial_stats.n_intersections);
    println!("  Mean strength: {:.4}", initial_stats.mean_strength);
    println!("  Information (variance): {:.4}", initial_stats.information);
    println!();

    // Phase 1: Let the system evolve freely
    println!("═══════════════════════════════════════════════════════════════════");
    println!("PHASE 1: Free Evolution (no external input)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    for i in 0..5 {
        for _ in 0..100 {
            substrate.evolve(0.01);
        }
        let stats = substrate.statistics();
        println!(
            "  t={:.1}: relations={}, patterns={}, sync={:.3}, info={:.4}",
            stats.time,
            stats.n_relations,
            stats.n_patterns,
            stats.sync_order,
            stats.information
        );
    }

    // Phase 2: Create preferential pathways (memory formation)
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 2: Memory Formation (repeated path activation)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let memory_path_1 = vec![0, 1, 2, 3, 4, 5];
    let memory_path_2 = vec![10, 11, 12, 13, 14];
    let memory_path_3 = vec![20, 21, 22, 23];

    println!("  Activating paths repeatedly to form 'memories'...");
    println!("  Path 1: {:?}", memory_path_1);
    println!("  Path 2: {:?}", memory_path_2);
    println!("  Path 3: {:?}", memory_path_3);
    println!();

    for i in 0..10 {
        // Activate paths
        for _ in 0..10 {
            substrate.activate_path(&memory_path_1);
            substrate.activate_path(&memory_path_2);
            substrate.activate_path(&memory_path_3);
        }

        // Let system evolve
        for _ in 0..50 {
            substrate.evolve(0.01);
        }

        let stats = substrate.statistics();
        let patterns = substrate.persistent_patterns();

        println!(
            "  Iteration {}: patterns={}, strongest_stability={:.3}",
            i + 1,
            patterns.len(),
            patterns.iter().map(|p| p.stability).fold(0.0_f64, f64::max)
        );
    }

    // Phase 3: Test persistence under perturbation
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("PHASE 3: Perturbation Test (do patterns survive?)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let patterns_before = substrate.persistent_patterns().len();
    let stats_before = substrate.statistics();

    println!("  Before perturbation:");
    println!("    Patterns: {}", patterns_before);
    println!("    Information: {:.4}", stats_before.information);
    println!("    Sync order: {:.4}", stats_before.sync_order);

    // Apply perturbation
    println!("\n  Applying perturbation (magnitude=0.2)...\n");
    substrate.apply_perturbation(0.2);

    // Let system recover
    for _ in 0..200 {
        substrate.evolve(0.01);
    }

    let patterns_after = substrate.persistent_patterns().len();
    let stats_after = substrate.statistics();

    println!("  After perturbation + recovery:");
    println!("    Patterns: {}", patterns_after);
    println!("    Information: {:.4}", stats_after.information);
    println!("    Sync order: {:.4}", stats_after.sync_order);

    // Phase 4: Analysis
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("ANALYSIS: Did Persistent Patterns Emerge?");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let patterns = substrate.persistent_patterns();

    if patterns.is_empty() {
        println!("  ❌ No persistent patterns detected.");
        println!();
        println!("  This could mean:");
        println!("    • Parameters need tuning");
        println!("    • More evolution time needed");
        println!("    • The dynamics don't support pattern formation");
    } else {
        println!("  ✓ {} persistent pattern(s) detected!", patterns.len());
        println!();

        for (i, pattern) in patterns.iter().enumerate() {
            println!("  Pattern {}:", i + 1);
            println!("    Relations: {}", pattern.relations.len());
            println!("    Stability: {:.4}", pattern.stability);
            println!("    Lifetime: {:.2}", pattern.lifetime);
        }
    }

    // Check if information emerged
    println!("\n  Information Emergence:");
    if stats_after.information > 0.05 {
        println!("    ✓ Structural differentiation detected (info={:.4})", stats_after.information);
    } else {
        println!("    ❌ Low differentiation (info={:.4})", stats_after.information);
    }

    // Check if synchronization emerged
    println!("\n  Synchronization:");
    if stats_after.sync_order > 0.3 {
        println!("    ✓ Partial synchronization detected (r={:.4})", stats_after.sync_order);
    } else {
        println!("    ○ Low synchronization (r={:.4})", stats_after.sync_order);
    }

    // Check perturbation survival
    println!("\n  Perturbation Survival:");
    if patterns_after > 0 && patterns_after >= patterns_before / 2 {
        println!("    ✓ Patterns survived perturbation!");
    } else if patterns_after > 0 {
        println!("    ○ Some patterns survived ({}/{})", patterns_after, patterns_before);
    } else {
        println!("    ❌ Patterns did not survive perturbation");
    }

    // Final verdict
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let has_patterns = !patterns.is_empty();
    let has_information = stats_after.information > 0.05;
    let survived_perturbation = patterns_after > 0;

    if has_patterns && has_information && survived_perturbation {
        println!("  🎉 SUCCESS: Persistent patterns emerged from relational dynamics!");
        println!();
        println!("  This is the first ingredient of:");
        println!("    • Memory (preferential pathways)");
        println!("    • Identity (stable structures)");
        println!("    • Information (structural differentiation)");
        println!();
        println!("  The 'conceptual atom' of QSpace may be viable.");
    } else if has_patterns || has_information {
        println!("  ⚠️  PARTIAL: Some emergence detected, but not complete.");
        println!();
        println!("  Suggestions:");
        println!("    • Increase evolution time");
        println!("    • Adjust coupling strength");
        println!("    • Try different initial topologies");
    } else {
        println!("  ❌ FAILURE: No significant emergence detected.");
        println!();
        println!("  The theory may need revision, or parameters need significant tuning.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE QUESTION WE'RE TRYING TO ANSWER:");
    println!("═══════════════════════════════════════════════════════════════════");
    println!();
    println!("  \"What is the minimal structure of relations capable of");
    println!("   spontaneously generating information, memory, observation,");
    println!("   and quantum behavior?\"");
    println!();
    println!("  Today's experiment tested the first step:");
    println!("  Can persistent patterns emerge from dynamic relations?");
    println!();
}
