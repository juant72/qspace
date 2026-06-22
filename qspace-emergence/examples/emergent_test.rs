//! Experiment 7: Do Constraints Emerge?
//!
//! The critical question: Are constraints fundamental or do they
//! emerge spontaneously from interaction between possibilities?
//!
//! If emergent constraints work as well as external ones,
//! we descend another level toward the conceptual atom.

use qspace_emergence::emergent_constraint::{
    EmergentSubstrate, ExternalSubstrate, Config
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 7: Do Constraints Emerge?                         ║");
    println!("║     Searching for the next level down                            ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Question: Are constraints FUNDAMENTAL or do they EMERGE");
    println!("  spontaneously from interactions between relations?\n");

    println!("  Two universes:");
    println!("    A) External Constraints - Rules programmed from outside");
    println!("    B) Emergent Constraints - Constraints arise from disagreement\n");

    println!("  If B ≈ A or B > A: Constraints are NOT fundamental");
    println!("  They emerge from the dynamics itself.\n");

    let n_trials = 20;
    let n_inter = 40;
    let prob = 0.15;
    let steps = 300;
    let paths: Vec<Vec<u64>> = vec![
        vec![0, 1, 2, 3, 4],
        vec![0, 1, 5, 6],
        vec![10, 11, 12, 13],
        vec![4, 6, 13],
    ];

    println!("═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE A: External Constraints (programmed rules)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut a_q, mut a_c, mut a_s, mut a_d, mut a_con) = (vec![], vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = ExternalSubstrate::new(n_inter, prob, Config::default());
        for step in 0..steps {
            if step % 10 == 0 { for p in &paths { sub.activate_path(p, 0.05); } }
            sub.evolve(0.01);
        }
        let (s, d, c, q, con) = sub.measure();
        a_q.push(q); a_c.push(c); a_s.push(s); a_d.push(d); a_con.push(con);
        if t < 3 { 
            println!("    Trial {}: Q={:.4}, Diff={:.4}, Constraint={:.4}", t+1, q, d, con); 
        }
    }
    println!("    ...\n");
    let avg = |v: &Vec<f64>| v.iter().sum::<f64>() / v.len() as f64;
    let (avg_a_q, avg_a_c, avg_a_d, avg_a_con) = (avg(&a_q), avg(&a_c), avg(&a_d), avg(&a_con));
    println!("  EXTERNAL Results: Q={:.4}, Corr={:.4}, Diff={:.4}, Constraint={:.4}", 
        avg_a_q, avg_a_c, avg_a_d, avg_a_con);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE B: Emergent Constraints (self-organization)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut b_q, mut b_c, mut b_s, mut b_d, mut b_con) = (vec![], vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = EmergentSubstrate::new(n_inter, prob, Config::default());
        for step in 0..steps {
            if step % 10 == 0 { for p in &paths { sub.activate_path(p, 0.05); } }
            sub.evolve(0.01);
        }
        let (s, d, c, q, con) = sub.measure();
        b_q.push(q); b_c.push(c); b_s.push(s); b_d.push(d); b_con.push(con);
        if t < 3 { 
            println!("    Trial {}: Q={:.4}, Diff={:.4}, Constraint={:.4}", t+1, q, d, con); 
        }
    }
    println!("    ...\n");
    let (avg_b_q, avg_b_c, avg_b_d, avg_b_con) = (avg(&b_q), avg(&b_c), avg(&b_d), avg(&b_con));
    println!("  EMERGENT Results: Q={:.4}, Corr={:.4}, Diff={:.4}, Constraint={:.4}", 
        avg_b_q, avg_b_c, avg_b_d, avg_b_con);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARATIVE ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────┬────────────┬────────────┐");
    println!("  │ Metric          │  External  │  Emergent  │");
    println!("  ├─────────────────┼────────────┼────────────┤");
    println!("  │ Quantum Score   │   {:.4}   │   {:.4}   │", avg_a_q, avg_b_q);
    println!("  │ Long-Range Corr │   {:.4}   │   {:.4}   │", avg_a_c, avg_b_c);
    println!("  │ Differentiation │   {:.4}   │   {:.4}   │", avg_a_d, avg_b_d);
    println!("  │ Avg Constraint  │   {:.4}   │   {:.4}   │", avg_a_con, avg_b_con);
    println!("  └─────────────────┴────────────┴────────────┘");

    let diff_pct = ((avg_b_q - avg_a_q) / avg_a_q * 100.0).abs();

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Difference in Quantum Score: {:.1}%", diff_pct);

    if avg_b_q >= avg_a_q * 0.9 {
        println!("\n  ✓ CONSTRAINTS EMERGE!");
        println!();
        println!("  Emergent constraints perform as well as external ones.");
        println!("  Constraints are NOT fundamental - they arise from dynamics.");
        println!();
        println!("  This means we can descend another level:");
        println!();
        println!("    OLD: Possibility → Constraint → Differentiation");
        println!();
        println!("    NEW: Potential → Interaction → Auto-Constraint → Differentiation");
        println!();
        println!("  The constraint is a PRODUCT, not an INPUT.");
    } else {
        println!("\n  ○ External constraints still superior");
        println!();
        println!("  Emergent constraints underperform by {:.1}%", diff_pct);
        println!("  Constraints may still be a necessary input.");
    }

    if avg_b_con > 0.1 {
        println!("\n  KEY OBSERVATION: Constraints DID emerge spontaneously");
        println!("    Average emergent constraint level: {:.4}", avg_b_con);
        println!("    This confirms self-organization is occurring.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE REFINED CHAIN");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  If constraints emerge, the chain becomes:");
    println!();
    println!("    POTENTIAL (raw, unconstrained)");
    println!("         ↓");
    println!("    INTERACTION (between potentials)");
    println!("         ↓");
    println!("    DISAGREEMENT (local differences)");
    println!("         ↓");
    println!("    AUTO-CONSTRAINT (emergent restriction)");
    println!("         ↓");
    println!("    DIFFERENTIATION");
    println!("         ↓");
    println!("    INFORMATION");
    println!("         ↓");
    println!("    CORRELATION");
    println!("         ↓");
    println!("    COHERENCE");
    println!("         ↓");
    println!("    QUANTUM-LIKE BEHAVIOR");
    println!();
    println!("  The only true primitives might be:");
    println!("    1. Potential (what CAN happen)");
    println!("    2. Interaction (potentials affecting each other)");
    println!();
    println!("  Everything else emerges.");
    println!();
}
