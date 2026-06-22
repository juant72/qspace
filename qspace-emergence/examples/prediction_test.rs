//! Experiment 5: Prediction vs Memory - The Decisive Test
//!
//! Three isolated universes:
//! A) Pure Relation - No memory, no expectation
//! B) Memory Only - Memory without expectation
//! C) Prediction Only - Expectation without memory history
//!
//! If Universe C wins: Prediction > Memory
//! The fundamental unit would be "relation capable of constraining possible futures"

use qspace_emergence::prediction::{
    PureSubstrate, MemoryOnlySubstrate, PredictiveSubstrate, UniverseConfig
};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 5: Prediction vs Memory                           ║");
    println!("║     The Decisive Test                                            ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Three isolated universes:");
    println!("    A) Pure Relation - No memory, no expectation");
    println!("    B) Memory Only - Accumulated history, no prediction");
    println!("    C) Prediction Only - Expectation without history storage\n");

    println!("  If Universe C wins, then:");
    println!("    The fundamental unit is not 'relation with memory'");
    println!("    but 'relation capable of constraining possible futures'\n");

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
    println!("UNIVERSE A: Pure Relation (no memory, no expectation)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut a_q, mut a_c, mut a_s, mut a_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = PureSubstrate::new(n_inter, prob, UniverseConfig::default());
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
    println!("  PURE Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", avg_a_q, avg_a_c, avg_a_s, avg_a_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE B: Memory Only (history without prediction)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut b_q, mut b_c, mut b_s, mut b_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = MemoryOnlySubstrate::new(n_inter, prob, UniverseConfig::default());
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
    println!("  MEMORY Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", avg_b_q, avg_b_c, avg_b_s, avg_b_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("UNIVERSE C: Prediction Only (expectation without history)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let (mut c_q, mut c_c, mut c_s, mut c_d) = (vec![], vec![], vec![], vec![]);
    for t in 0..n_trials {
        let mut sub = PredictiveSubstrate::new(n_inter, prob, UniverseConfig::default());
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
    println!("  PREDICTION Results: Q={:.4}, Corr={:.4}, Sync={:.4}, Diff={:.4}", avg_c_q, avg_c_c, avg_c_s, avg_c_d);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARATIVE ANALYSIS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────┬────────────┬────────────┬────────────┐");
    println!("  │ Metric          │   Pure     │  Memory    │ Prediction │");
    println!("  ├─────────────────┼────────────┼────────────┼────────────┤");
    println!("  │ Quantum Score   │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_q, avg_b_q, avg_c_q);
    println!("  │ Long-Range Corr │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_c, avg_b_c, avg_c_c);
    println!("  │ Sync            │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_s, avg_b_s, avg_c_s);
    println!("  │ Differentiation │   {:.4}   │   {:.4}   │   {:.4}   │", avg_a_d, avg_b_d, avg_c_d);
    println!("  └─────────────────┴────────────┴────────────┴────────────┘");

    // Determine winner
    let scores = [(avg_a_q, "Pure"), (avg_b_q, "Memory"), (avg_c_q, "Prediction")];
    let winner = scores.iter().max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap();
    
    let diff_scores = [(avg_a_d, "Pure"), (avg_b_d, "Memory"), (avg_c_d, "Prediction")];
    let diff_winner = diff_scores.iter().max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()).unwrap();

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Quantum Score Winner: {} ({:.4})", winner.1, winner.0);
    println!("  Differentiation Winner: {} ({:.4})", diff_winner.1, diff_winner.0);

    if winner.1 == "Prediction" {
        println!("\n  ✓ PREDICTION WINS!");
        println!();
        println!("  The fundamental unit is NOT 'relation with memory'");
        println!("  but 'relation capable of constraining possible futures'");
        println!();
        println!("  Memory is a CONSEQUENCE, not a CAUSE.");
        println!();
        println!("  New chain:");
        println!("    Relation → Prediction → Differentiation → ...");
        println!("                    ↓");
        println!("                 Memory (emergent)");
    } else if winner.1 == "Memory" {
        println!("\n  ✓ MEMORY WINS!");
        println!();
        println!("  Memory is indeed the causal ingredient.");
        println!("  The original hypothesis stands.");
    } else {
        println!("\n  ○ PURE RELATION WINS!");
        println!();
        println!("  Neither memory nor prediction is essential.");
        println!("  The dynamics alone produce emergence.");
        println!("  Both memory and prediction may be incidental.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if avg_c_d > avg_a_d && avg_c_d > avg_b_d {
        println!("  KEY FINDING: Prediction maintains DIFFERENTIATION");
        println!();
        println!("  This suggests prediction acts as an 'anti-collapse' force.");
        println!("  Relations that 'expect' different futures stay different.");
        println!();
        println!("  The conceptual atom might be:");
        println!("    'A relation that encodes possible futures and uses those");
        println!("     possibilities to influence its present evolution.'");
    }

    if avg_c_c > avg_b_c {
        println!("\n  Prediction also produces higher correlation than memory alone.");
        println!("  This is unexpected and suggests prediction creates structure.");
    }

    println!();
}
