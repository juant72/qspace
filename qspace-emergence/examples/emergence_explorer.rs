//! Example: Exploring Quantum Emergence
//!
//! This example demonstrates how to use QSpace-Emergence to investigate
//! whether quantum-like behavior can emerge from relational dynamics.

use qspace_emergence::{
    EmergenceConfig, EmergenceSimulation, GraphTopology,
    EmergenceBridge,
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════╗");
    println!("║         QSpace-Emergence: Quantum Emergence Explorer         ║");
    println!("╚══════════════════════════════════════════════════════════════╝\n");

    // Configure the emergence simulation
    let config = EmergenceConfig {
        n_nodes: 100,
        topology: GraphTopology::SmallWorld { k: 6, beta: 0.3 },
        dt: 0.01,
        coupling: 0.5,
        noise: 0.01,
        memory_depth: 100,
        pattern_threshold: 0.7,
    };

    println!("Configuration:");
    println!("  Nodes: {}", config.n_nodes);
    println!("  Topology: Small-World (k=6, β=0.3)");
    println!("  Coupling: {}", config.coupling);
    println!("  Noise: {}", config.noise);
    println!();

    // Create simulation
    let mut sim = EmergenceSimulation::new(config);

    println!("Running emergence simulation...\n");

    // Run simulation in phases
    let phases = [
        (100, "Initial dynamics"),
        (200, "Pattern formation"),
        (300, "Stabilization"),
        (400, "Emergence check"),
    ];

    for (steps, phase_name) in phases {
        sim.run(steps);
        let metrics = sim.compute_metrics();

        println!("Phase: {} ({} steps)", phase_name, steps);
        println!("  Superposition Index:     {:.4}", metrics.superposition_index);
        println!("  Interference Visibility: {:.4}", metrics.interference_visibility);
        println!("  Entanglement Measure:    {:.4}", metrics.entanglement_measure);
        println!("  Born Rule Fidelity:      {:.4}", metrics.born_rule_fidelity);
        println!("  Effective Dimension:     {:.2}", metrics.effective_dimension);
        println!("  Information (bits):      {:.2}", metrics.information_bits);
        println!("  Observer Score:          {:.4}", metrics.observer_score);
        println!();
    }

    // Check quantum axioms
    println!("═══════════════════════════════════════════════════════════════");
    println!("Quantum Axiom Verification:");
    println!("═══════════════════════════════════════════════════════════════\n");

    let axiom_check = EmergenceBridge::verify_quantum_axioms(
        &sim.graph,
        &sim.patterns,
        &sim.information,
        &sim.geometry,
    );

    println!("  Superposition emerged:  {}", if axiom_check.superposition { "✓" } else { "✗" });
    println!("  Interference emerged:   {}", if axiom_check.interference { "✓" } else { "✗" });
    println!("  Entanglement emerged:   {}", if axiom_check.entanglement { "✓" } else { "✗" });
    println!("  Born Rule fidelity:     {:.2}%", axiom_check.born_rule * 100.0);
    println!("  Unitarity:              {:.2}%", axiom_check.unitarity * 100.0);
    println!("  Overall Quantum Score:  {:.2}%", axiom_check.quantum_score * 100.0);
    println!();

    if axiom_check.is_quantum() {
        println!("🎉 QUANTUM BEHAVIOR HAS EMERGED!");
    } else {
        println!("⏳ Quantum behavior not yet fully emerged.");
        println!("   Try: more nodes, longer simulation, different topology.");
    }

    // Look for qubit candidates
    println!("\n═══════════════════════════════════════════════════════════════");
    println!("Qubit Candidates:");
    println!("═══════════════════════════════════════════════════════════════\n");

    let qubit_candidates = sim.get_qubit_candidates();
    if qubit_candidates.is_empty() {
        println!("  No stable qubit-like patterns found yet.");
    } else {
        for (i, pattern) in qubit_candidates.iter().enumerate() {
            println!("  Candidate {}: {} nodes, stability={:.3}, info={:.2} bits",
                i + 1,
                pattern.nodes.len(),
                pattern.stability,
                pattern.information_content
            );
        }
    }

    // Look for entangled pairs
    println!("\n═══════════════════════════════════════════════════════════════");
    println!("Entangled Pattern Pairs:");
    println!("═══════════════════════════════════════════════════════════════\n");

    let entangled_pairs = sim.get_entangled_pairs();
    if entangled_pairs.is_empty() {
        println!("  No strongly entangled pairs found yet.");
    } else {
        for (i, (p1, p2, ent)) in entangled_pairs.iter().enumerate().take(5) {
            println!("  Pair {}: Pattern {} ↔ Pattern {}, entanglement={:.3}",
                i + 1, p1.id, p2.id, ent
            );
        }
    }

    // Try to construct Hilbert space
    println!("\n═══════════════════════════════════════════════════════════════");
    println!("Emergent Hilbert Space:");
    println!("═══════════════════════════════════════════════════════════════\n");

    if let Some(hilbert) = EmergenceBridge::construct_hilbert_space(&sim.patterns) {
        println!("  ✓ Hilbert space constructed!");
        println!("  Dimension: {}", hilbert.dimension);
        println!("  Basis states: {} patterns", hilbert.basis.len());
    } else {
        println!("  ✗ Could not construct Hilbert space (need more stable patterns)");
    }

    // ER=EPR correlation
    println!("\n═══════════════════════════════════════════════════════════════");
    println!("ER=EPR Correlation (Entanglement ↔ Geometry):");
    println!("═══════════════════════════════════════════════════════════════\n");

    let er_epr = EmergenceBridge::er_epr_correlation(
        &sim.patterns,
        &sim.information,
        &sim.geometry,
    );
    println!("  Correlation: {:.3}", er_epr);
    if er_epr > 0.5 {
        println!("  → Strong correlation suggests geometry-entanglement connection!");
    }

    println!("\n═══════════════════════════════════════════════════════════════");
    println!("Research Question:");
    println!("═══════════════════════════════════════════════════════════════");
    println!();
    println!("  \"Can qubits, entanglement, and Hilbert space emerge");
    println!("   naturally from relational dynamics?\"");
    println!();
    println!("  This simulation explores that fundamental question.");
    println!();
}
