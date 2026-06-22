//! Experiment 12: Bell, Born, and Hilbert
//!
//! The decisive tests:
//! 1. BELL: Do correlations violate classical bounds? (S > 2)
//! 2. BORN: Do probabilities emerge quadratically? (P ∝ Δ²)
//! 3. HILBERT: Does a vector space structure emerge?

use std::collections::HashMap;
use rand::Rng;

const CRITICAL_EPSILON: f64 = 0.0075;

#[derive(Clone, Debug)]
pub struct BellAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
}

impl BellAtom {
    pub fn new(id: u64, a: u64, b: u64, eps: f64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: 0.5 + rng.gen_range(-eps..eps),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
        }
    }
}

pub struct BellSubstrate {
    atoms: HashMap<u64, BellAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
}

impl BellSubstrate {
    pub fn new(n: usize, eps: f64) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
        };
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < 0.15 {
                    s.create_atom(i as u64, j as u64, eps);
                }
            }
        }
        s
    }
    
    fn create_atom(&mut self, a: u64, b: u64, eps: f64) {
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, BellAtom::new(id, a, b, eps));
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
    }
    
    fn neighbors(&self, id: u64) -> Vec<u64> {
        let Some(a) = self.atoms.get(&id) else { return vec![]; };
        let mut n = Vec::new();
        if let Some(v) = self.intersections.get(&a.endpoints.0) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        if let Some(v) = self.intersections.get(&a.endpoints.1) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        n.sort(); n.dedup(); n
    }
    
    pub fn evolve(&mut self, dt: f64) {
        let diffs: HashMap<u64, f64> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut total = 0.0;
            let mut count = 0;
            for nid in &neighbors {
                if let Some(nb) = self.atoms.get(nid) {
                    total += (a.strength - nb.strength).abs();
                    count += 1;
                }
            }
            (id, if count > 0 { total / count as f64 } else { 0.0 })
        }).collect();
        
        let phase_updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut dp = 0.0;
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    dp += 0.1 * (nb.phase - a.phase).sin();
                }
            }
            (id, dp)
        }).collect();
        
        let strength_updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let my_diff = diffs.get(&id).copied().unwrap_or(0.0);
            let neighbors = self.neighbors(id);
            let mut ds = 0.0;
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    let coupling = 0.1 * a.strength * nb.strength;
                    if my_diff > 0.01 {
                        let dir = if a.strength > nb.strength { 1.0 } else { -1.0 };
                        ds += dir * my_diff * coupling;
                    } else {
                        ds += (nb.strength - a.strength) * coupling * 0.1;
                    }
                }
            }
            (id, ds)
        }).collect();
        
        for (id, dp) in phase_updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                a.phase = (a.phase + dp * dt) % std::f64::consts::TAU;
            }
        }
        for (id, ds) in strength_updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                a.strength = (a.strength + ds * dt).clamp(0.001, 0.999);
            }
        }
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - 0.001 * dt;
        }
    }
    
    /// Measure correlation E(a,b) between two "measurement settings"
    fn correlation(&self, region_a: &[u64], region_b: &[u64], angle_a: f64, angle_b: f64) -> f64 {
        let mut corr_sum = 0.0;
        let mut count = 0;
        
        for &ia in region_a {
            for &ib in region_b {
                if let (Some(atoms_a), Some(atoms_b)) = 
                    (self.intersections.get(&ia), self.intersections.get(&ib)) {
                    for &aid in atoms_a {
                        for &bid in atoms_b {
                            if let (Some(aa), Some(ab)) = (self.atoms.get(&aid), self.atoms.get(&bid)) {
                                // Measurement outcome based on phase relative to angle
                                let outcome_a = if (aa.phase - angle_a).cos() > 0.0 { 1.0 } else { -1.0 };
                                let outcome_b = if (ab.phase - angle_b).cos() > 0.0 { 1.0 } else { -1.0 };
                                corr_sum += outcome_a * outcome_b * aa.strength * ab.strength;
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
        if count > 0 { corr_sum / count as f64 } else { 0.0 }
    }
}

/// TEST 1: BELL INEQUALITY
fn test_bell(substrate: &BellSubstrate) -> (f64, &'static str) {
    let n = substrate.intersections.len();
    if n < 20 { return (0.0, "INSUFFICIENT DATA"); }
    
    // Define two regions (Alice and Bob)
    let region_a: Vec<u64> = (0..n/4).map(|x| x as u64).collect();
    let region_b: Vec<u64> = (3*n/4..n).map(|x| x as u64).collect();
    
    // Four measurement angles (optimal for Bell violation)
    let a = 0.0;
    let a_prime = std::f64::consts::PI / 2.0;
    let b = std::f64::consts::PI / 4.0;
    let b_prime = 3.0 * std::f64::consts::PI / 4.0;
    
    // CHSH correlations
    let e_ab = substrate.correlation(&region_a, &region_b, a, b);
    let e_ab_prime = substrate.correlation(&region_a, &region_b, a, b_prime);
    let e_a_prime_b = substrate.correlation(&region_a, &region_b, a_prime, b);
    let e_a_prime_b_prime = substrate.correlation(&region_a, &region_b, a_prime, b_prime);
    
    // CHSH parameter S
    let s = (e_ab + e_ab_prime + e_a_prime_b - e_a_prime_b_prime).abs();
    
    let verdict = if s <= 2.0 {
        "CLASSICAL (S ≤ 2)"
    } else if s <= 2.828 {
        "QUANTUM-LIKE (2 < S ≤ 2√2)"
    } else {
        "SUPER-QUANTUM (S > 2√2) - CHECK FOR ERRORS"
    };
    
    (s, verdict)
}

/// TEST 2: BORN RULE
fn test_born_rule(substrate: &BellSubstrate) -> (f64, bool) {
    let atoms: Vec<&BellAtom> = substrate.atoms.values().collect();
    if atoms.len() < 20 { return (0.0, false); }
    
    // Collect (amplitude, observed_frequency) pairs
    let mut amplitude_freq: Vec<(f64, f64)> = Vec::new();
    
    // Group atoms by strength bins and count "events"
    let mut bins: HashMap<i32, (f64, usize)> = HashMap::new();
    for atom in &atoms {
        let bin = (atom.strength * 20.0) as i32;
        let entry = bins.entry(bin).or_insert((0.0, 0));
        entry.0 += atom.strength;
        entry.1 += 1;
    }
    
    let total: usize = bins.values().map(|(_, c)| c).sum();
    for (_, (amp_sum, count)) in bins {
        let avg_amp = amp_sum / count as f64;
        let freq = count as f64 / total as f64;
        amplitude_freq.push((avg_amp, freq));
    }
    
    // Test P ∝ Δ (linear) vs P ∝ Δ² (quadratic)
    let mut linear_error = 0.0;
    let mut quadratic_error = 0.0;
    
    // Normalize
    let amp_sum: f64 = amplitude_freq.iter().map(|(a, _)| *a).sum();
    let amp_sq_sum: f64 = amplitude_freq.iter().map(|(a, _)| a.powi(2)).sum();
    
    for (amp, freq) in &amplitude_freq {
        let linear_pred = amp / amp_sum;
        let quadratic_pred = amp.powi(2) / amp_sq_sum;
        
        linear_error += (freq - linear_pred).abs();
        quadratic_error += (freq - quadratic_pred).abs();
    }
    
    // Born rule score: how much better is quadratic than linear?
    let born_score = if quadratic_error > 0.001 {
        linear_error / quadratic_error
    } else {
        1.0
    };
    
    // Born rule holds if quadratic is significantly better
    (born_score, born_score > 1.2)
}

/// TEST 3: HILBERT-LIKE STRUCTURE
fn test_hilbert_structure(substrate: &BellSubstrate) -> (f64, bool) {
    let atoms: Vec<&BellAtom> = substrate.atoms.values().take(50).collect();
    if atoms.len() < 10 { return (0.0, false); }
    
    // Build similarity matrix M(i,j)
    let n = atoms.len();
    let mut matrix: Vec<Vec<f64>> = vec![vec![0.0; n]; n];
    
    for i in 0..n {
        for j in 0..n {
            if i == j {
                matrix[i][j] = 1.0;
            } else {
                // Similarity based on strength and phase
                let strength_sim = 1.0 - (atoms[i].strength - atoms[j].strength).abs();
                let phase_diff = (atoms[i].phase - atoms[j].phase).abs();
                let phase_sim = phase_diff.cos().abs();
                matrix[i][j] = strength_sim * phase_sim;
            }
        }
    }
    
    // Check if matrix is positive semi-definite (necessary for inner product space)
    // Simplified: check if diagonal dominance holds (sufficient condition)
    let mut psd_score = 0.0;
    for i in 0..n {
        let diag = matrix[i][i];
        let off_diag_sum: f64 = (0..n).filter(|&j| j != i).map(|j| matrix[i][j].abs()).sum();
        if diag >= off_diag_sum {
            psd_score += 1.0;
        }
    }
    psd_score /= n as f64;
    
    // Check triangle inequality in induced "distance"
    let mut triangle_satisfied = 0;
    let mut triangle_total = 0;
    
    for i in 0..n.min(15) {
        for j in (i+1)..n.min(15) {
            for k in (j+1)..n.min(15) {
                let d_ij = (1.0 - matrix[i][j]).sqrt();
                let d_jk = (1.0 - matrix[j][k]).sqrt();
                let d_ik = (1.0 - matrix[i][k]).sqrt();
                
                triangle_total += 1;
                if d_ik <= d_ij + d_jk + 0.01 {
                    triangle_satisfied += 1;
                }
            }
        }
    }
    
    let triangle_score = if triangle_total > 0 {
        triangle_satisfied as f64 / triangle_total as f64
    } else {
        0.0
    };
    
    // Combined Hilbert score
    let hilbert_score = (psd_score + triangle_score) / 2.0;
    
    (hilbert_score, hilbert_score > 0.8)
}

/// TEST 4: CONSERVATION LAW (Unitarity proxy)
fn test_conservation(substrate: &mut BellSubstrate) -> (f64, bool) {
    // Measure total "norm" before evolution
    let norm_before: f64 = substrate.atoms.values()
        .map(|a| a.strength.powi(2))
        .sum::<f64>()
        .sqrt();
    
    // Evolve
    for _ in 0..50 {
        substrate.evolve(0.1);
    }
    
    // Measure after
    let norm_after: f64 = substrate.atoms.values()
        .map(|a| a.strength.powi(2))
        .sum::<f64>()
        .sqrt();
    
    // Conservation score (1.0 = perfect conservation)
    let conservation = if norm_before > 0.001 {
        1.0 - ((norm_after - norm_before) / norm_before).abs()
    } else {
        0.0
    };
    
    (conservation, conservation > 0.9)
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 12: Bell, Born, and Hilbert                       ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  The decisive mathematical tests.");
    println!("  Using critical point: ε_c ≈ {:.4}\n", CRITICAL_EPSILON);

    // Run multiple trials
    let trials = 10;
    let mut bell_results = Vec::new();
    let mut born_results = Vec::new();
    let mut hilbert_results = Vec::new();
    let mut conservation_results = Vec::new();

    println!("  Running {} trials...\n", trials);

    for t in 0..trials {
        print!("  Trial {}/{}...", t+1, trials);
        
        let mut substrate = BellSubstrate::new(100, CRITICAL_EPSILON);
        for _ in 0..200 { substrate.evolve(0.1); }
        
        let (s, _) = test_bell(&substrate);
        bell_results.push(s);
        
        let (born, _) = test_born_rule(&substrate);
        born_results.push(born);
        
        let (hilbert, _) = test_hilbert_structure(&substrate);
        hilbert_results.push(hilbert);
        
        let (cons, _) = test_conservation(&mut substrate);
        conservation_results.push(cons);
        
        println!(" S={:.3}, Born={:.2}, Hilbert={:.2}, Cons={:.2}", s, born, hilbert, cons);
    }

    // Statistics
    let avg_s = bell_results.iter().sum::<f64>() / trials as f64;
    let avg_born = born_results.iter().sum::<f64>() / trials as f64;
    let avg_hilbert = hilbert_results.iter().sum::<f64>() / trials as f64;
    let avg_cons = conservation_results.iter().sum::<f64>() / trials as f64;

    let std_s = (bell_results.iter().map(|x| (x - avg_s).powi(2)).sum::<f64>() / trials as f64).sqrt();

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 1: BELL INEQUALITY (CHSH)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Classical bound:     S ≤ 2.000");
    println!("  Tsirelson bound:     S ≤ 2.828 (2√2)");
    println!();
    println!("  QSpace result:       S = {:.3} ± {:.3}", avg_s, std_s);
    println!();

    if avg_s <= 2.0 {
        println!("  Verdict: ○ CLASSICAL");
        println!("           Correlations do not violate Bell inequality.");
    } else if avg_s <= 2.828 {
        println!("  Verdict: ✓ QUANTUM-LIKE VIOLATION!");
        println!("           S > 2 suggests non-classical correlations.");
        println!("           This is the signature of entanglement-like behavior.");
    } else {
        println!("  Verdict: ⚠ SUPER-QUANTUM (check for errors)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 2: BORN RULE (P ∝ Δ²)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Question: Are probabilities quadratic in amplitude?");
    println!();
    println!("  Born score (quadratic/linear fit ratio): {:.2}", avg_born);
    println!();

    if avg_born > 1.5 {
        println!("  Verdict: ✓ STRONG BORN-LIKE BEHAVIOR");
        println!("           Probabilities scale closer to Δ² than Δ.");
    } else if avg_born > 1.2 {
        println!("  Verdict: ⚠ WEAK BORN-LIKE BEHAVIOR");
        println!("           Some quadratic tendency, but not conclusive.");
    } else {
        println!("  Verdict: ○ NO BORN RULE");
        println!("           Probabilities do not show quadratic scaling.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 3: HILBERT-LIKE STRUCTURE");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Question: Does a vector space structure emerge?");
    println!();
    println!("  Hilbert score (PSD + triangle): {:.1}%", avg_hilbert * 100.0);
    println!();

    if avg_hilbert > 0.9 {
        println!("  Verdict: ✓ STRONG HILBERT-LIKE STRUCTURE");
        println!("           Similarity matrix is consistent with inner product space.");
    } else if avg_hilbert > 0.7 {
        println!("  Verdict: ⚠ PARTIAL HILBERT STRUCTURE");
        println!("           Some vector space properties emerge.");
    } else {
        println!("  Verdict: ○ NO HILBERT STRUCTURE");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 4: CONSERVATION LAW (Unitarity Proxy)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Question: Is there an emergent conserved quantity?");
    println!();
    println!("  Conservation score: {:.1}%", avg_cons * 100.0);
    println!();

    if avg_cons > 0.95 {
        println!("  Verdict: ✓ STRONG CONSERVATION");
        println!("           A norm-like quantity is approximately conserved.");
    } else if avg_cons > 0.8 {
        println!("  Verdict: ⚠ PARTIAL CONSERVATION");
    } else {
        println!("  Verdict: ○ NO CONSERVATION");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("FINAL ASSESSMENT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let bell_pass = avg_s > 2.0 && avg_s <= 2.828;
    let born_pass = avg_born > 1.2;
    let hilbert_pass = avg_hilbert > 0.7;
    let cons_pass = avg_cons > 0.8;

    let tests_passed = [bell_pass, born_pass, hilbert_pass, cons_pass]
        .iter().filter(|&&x| x).count();

    println!("  ┌─────────────────────────┬──────────┬─────────────┐");
    println!("  │ Test                    │ Status   │ Value       │");
    println!("  ├─────────────────────────┼──────────┼─────────────┤");
    println!("  │ Bell Violation (S>2)    │ {:8} │ S = {:.3}   │", 
        if bell_pass { "✓ PASS" } else { "○ FAIL" }, avg_s);
    println!("  │ Born Rule (P∝Δ²)        │ {:8} │ {:.2}        │", 
        if born_pass { "✓ PASS" } else { "○ FAIL" }, avg_born);
    println!("  │ Hilbert Structure       │ {:8} │ {:.1}%       │", 
        if hilbert_pass { "✓ PASS" } else { "○ FAIL" }, avg_hilbert * 100.0);
    println!("  │ Conservation Law        │ {:8} │ {:.1}%       │", 
        if cons_pass { "✓ PASS" } else { "○ FAIL" }, avg_cons * 100.0);
    println!("  └─────────────────────────┴──────────┴─────────────┘");
    println!();
    println!("  Mathematical tests passed: {}/4", tests_passed);
    println!();

    if tests_passed >= 3 {
        println!("  ★★★ STRONG MATHEMATICAL CONNECTION TO QM ★★★");
        println!();
        println!("  The critical dynamics at ε_c ≈ {} produce:", CRITICAL_EPSILON);
        println!("  structures that satisfy key mathematical properties");
        println!("  of quantum mechanics WITHOUT being programmed.");
        println!();
        println!("  This suggests the critical point may be connected to");
        println!("  the mathematical foundations of quantum theory.");
    } else if tests_passed >= 1 {
        println!("  ⚠ PARTIAL MATHEMATICAL CONNECTION");
        println!();
        println!("  Some quantum-like mathematical structures emerge,");
        println!("  but the connection is incomplete.");
    } else {
        println!("  ✗ NO MATHEMATICAL CONNECTION TO QM");
        println!();
        println!("  The critical dynamics do not reproduce the key");
        println!("  mathematical structures of quantum mechanics.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE CENTRAL QUESTION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Can the law:");
    println!();
    println!("    d(Δ)/dt changes sign at ε_c");
    println!();
    println!("  reproduce the mathematical structures exclusive to QM?");
    println!();
    println!("  If Bell, Born, or Hilbert emerge naturally from:");
    println!();
    println!("    Potentials + Interaction + Critical Amplification");
    println!();
    println!("  then QSpace stops being just a conceptual exploration");
    println!("  and becomes a physical/mathematical proposal worthy");
    println!("  of serious study.");
    println!();
}
