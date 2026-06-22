//! Experiment 6: Possibilities vs Prediction
//!
//! Is prediction fundamental, or is it a manifestation of something deeper?
//!
//! A) Possibilities Only - Relation knows possibilities, favors none
//! B) Possibilities + Prediction - Relation constrains which futures are likely
//!
//! If A ≈ B: The space of possibilities is fundamental, not prediction
//! If B >> A: Prediction adds something essential

use qspace_emergence::possibility::{
    PossibilitySubstrate, ConstrainedSubstrate, UniverseConfig
};
use qspace_emergence::prediction::PredictiveSubstrate;

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 6: Possibilities vs Prediction                    ║");
    println!("║     Is prediction fundamental or emergent?                       ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Question: Is prediction the fundamental ingredient,");
    println!("  or is it a manifestation of the SPACE OF POSSIBILITIES?\n");

    println!("  Three universes:");
    println!("    A) Possibilities Only - uniform distribution, no preference");
    println!("    B) Constrained Possibilities - weighted distribution + prediction");
    println!("    C) Pure Prediction (from Exp 5) - expectation without explicit space\n");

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
    println!("UNIVERSE A: Possibilities Only (no prediction)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut a_q, mut a_c, mut a_s, mut a_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = PossibilitySubstrate::new(n_inter, prob, UniverseConfig::default());
        for step in 0..steps {
            if step % 10 == 0 { for p in &paths { sub.activate_path(p, 0.05); } }
            sub.evolve(0.01);
        }
        let (s, d, c, q) = sub.measure();
        a_q.push(q); a_c.push(c); a_s.push(s); a_d.push(d);
        if t < 3 { println!("    Trial {}: Q={:.4}, C={:.4}, S={:.4}, D={:.4}", t+1, q, c, s, d); }
    }
    println!("    ...\n");
    let (avg_a_q, avg_a_c, avg_a_s, avg_a_d) = (
        a_q.iter().sum::<f64>() / n_trials as f64,
        a_c.iter().sum::<f64>() / n_trials as f64,
        a_s.iter().sum::<f64>() / n_trials as f64,
        a_d.iter().sum::<f64>() / n_trials as f64,
    );
    println!("  POSSIBILITIES Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", 
        avg_a_q, avg_a_c, avg_a_s, avg_a_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE B: Constrained Possibilities + Prediction");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut b_q, mut b_c, mut b_s, mut b_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = ConstrainedSubstrate::new(n_inter, prob, UniverseConfig::default());
        for step in 0..steps {
            if step % 10 == 0 { for p in &paths { sub.activate_path(p, 0.05); } }
            sub.evolve(0.01);
        }
        let (s, d, c, q) = sub.measure();
        b_q.push(q); b_c.push(c); b_s.push(s); b_d.push(d);
        if t < 3 { println!("    Trial {}: Q={:.4}, C={:.4}, S={:.4}, D={:.4}", t+1, q, c, s, d); }
    }
    println!("    ...\n");
    let (avg_b_q, avg_b_c, avg_b_s, avg_b_d) = (
        b_q.iter().sum::<f64>() / n_trials as f64,
        b_c.iter().sum::<f64>() / n_trials as f64,
        b_s.iter().sum::<f64>() / n_trials as f64,
        b_d.iter().sum::<f64>() / n_trials as f64,
    );
    println!("  CONSTRAINED Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", 
        avg_b_q, avg_b_c, avg_b_s, avg_b_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE C: Pure Prediction (from Experiment 5)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut c_q, mut c_c, mut c_s, mut c_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let cfg = qspace_emergence::prediction::UniverseConfig::default();
        let mut sub = PredictiveSubstrate::new(n_inter, prob, cfg);
        for step in 0..steps {
            if step % 10 == 0 { for p in &paths { sub.activate_path(p, 0.05); } }
            sub.evolve(0.01);
        }
        let (s, d, c, q) = sub.measure();
        c_q.push(q); c_c.push(c); c_s.push(s); c_d.push(d);
        if t < 3 { println!("    Trial {}: Q={:.4}, C={:.4}, S={:.4}, D={:.4}", t+1, q, c, s, d); }
    }
    println!("    ...\n");
    let (avg_c_q, avg_c_c, avg_c_s, avg_c_d) = (
        c_q.iter().sum::<f64>() / n_trials as f64,
        c_c.iter().sum::<f64>() / n_trials as f64,
        c_s.iter().sum::<f64>() / n_trials as f64,
        c_d.iter().sum::<f64>() / n_trials as f64,
    );
    println!("  PREDICTION Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", 
        avg_c_q, avg_c_c, avg_c_s, avg_c_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARATIVE ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────┬────────────┬────────────┬────────────┐");
    println!("  │ Metric          │ Possibil.  │ Constrain. │ Prediction │");
    println!("  ├─────────────────┼────────────┼────────────┼────────────┤");
    println!("  │ Quantum Score   │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_q, avg_b_q, avg_c_q);
    println!("  │ Long-Range Corr │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_c, avg_b_c, avg_c_c);
    println!("  │ Sync            │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_s, avg_b_s, avg_c_s);
    println!("  │ Differentiation │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_d, avg_b_d, avg_c_d);
    println!("  └─────────────────┴────────────┴────────────┴────────────┘");

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let scores = [
        (avg_a_q, "Possibilities"),
        (avg_b_q, "Constrained"),
        (avg_c_q, "Prediction"),
    ];
    let winner = scores.iter().max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap();

    println!("  Quantum Score Winner: {} ({:.4})", winner.1, winner.0);

    let poss_vs_pred = (avg_a_q - avg_c_q).abs() / avg_c_q * 100.0;
    let const_vs_pred = (avg_b_q - avg_c_q).abs() / avg_c_q * 100.0;

    println!("\n  Difference from Pure Prediction:");
    println!("    Possibilities Only: {:.1}%", poss_vs_pred);
    println!("    Constrained:        {:.1}%", const_vs_pred);

    if poss_vs_pred < 10.0 {
        println!("\n  ○ POSSIBILITIES ≈ PREDICTION");
        println!();
        println!("  The space of possibilities alone produces similar results.");
        println!("  Prediction may not be fundamental - it may emerge from");
        println!("  the structure of possibility space itself.");
        println!();
        println!("  New candidate for fundamental unit:");
        println!("    'A relation defined by its space of accessible futures'");
    } else if winner.1 == "Prediction" {
        println!("\n  ✓ PREDICTION REMAINS WINNER");
        println!();
        println!("  Prediction adds something essential beyond raw possibilities.");
        println!("  The mechanism of CONSTRAINING futures matters.");
    } else if winner.1 == "Possibilities" {
        println!("\n  ✓ POSSIBILITIES WIN!");
        println!();
        println!("  Raw possibility space outperforms prediction!");
        println!("  The fundamental unit might be even simpler:");
        println!("    'A relation with a space of possible states'");
    } else {
        println!("\n  ✓ CONSTRAINED POSSIBILITIES WIN!");
        println!();
        println!("  The combination of possibilities + constraints is optimal.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE EMERGING CHAIN");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Based on all experiments so far:");
    println!();
    println!("    Possibility Space");
    println!("         ↓");
    println!("    Constraint/Restriction");
    println!("         ↓");
    println!("    Differentiation");
    println!("         ↓");
    println!("    Information");
    println!("         ↓");
    println!("    Correlation");
    println!("         ↓");
    println!("    Coherence");
    println!("         ↓");
    println!("    Quantum-like Behavior");
    println!();
    println!("  Notice: No qubits, particles, space-time, or observers.");
    println!("  This is exactly what one expects from a more fundamental level.");
    println!();
}
