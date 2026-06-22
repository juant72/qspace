//! Experiment 13: The Missing Ingredient
//!
//! Bell requires correlations that CANNOT be explained by local shared variables.
//! 
//! Two candidate ingredients:
//! A) Global shared state (non-factorizable)
//! B) Complex phases (not just real numbers)
//!
//! Hypothesis: QM's distinctive features are:
//! 1. Complex amplitudes
//! 2. Global states that cannot be decomposed into local parts

use std::collections::HashMap;
use rand::Rng;

const CRITICAL_EPSILON: f64 = 0.0075;

/// Complex number for quantum-like amplitudes
#[derive(Clone, Copy, Debug)]
struct Complex {
    re: f64,
    im: f64,
}

impl Complex {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn from_polar(mag: f64, phase: f64) -> Self {
        Self { re: mag * phase.cos(), im: mag * phase.sin() }
    }
    fn magnitude(&self) -> f64 { (self.re * self.re + self.im * self.im).sqrt() }
    fn phase(&self) -> f64 { self.im.atan2(self.re) }
    fn conjugate(&self) -> Self { Self { re: self.re, im: -self.im } }
    fn mul(&self, other: &Self) -> Self {
        Self {
            re: self.re * other.re - self.im * other.im,
            im: self.re * other.im + self.im * other.re,
        }
    }
    fn add(&self, other: &Self) -> Self {
        Self { re: self.re + other.re, im: self.im + other.im }
    }
    fn scale(&self, s: f64) -> Self {
        Self { re: self.re * s, im: self.im * s }
    }
}

/// Global mode that relations can share (non-local hidden variable)
#[derive(Clone, Debug)]
struct GlobalMode {
    amplitude: Complex,
    frequency: f64,
}

impl GlobalMode {
    fn new() -> Self {
        let mut rng = rand::thread_rng();
        Self {
            amplitude: Complex::from_polar(1.0, rng.gen_range(0.0..std::f64::consts::TAU)),
            frequency: rng.gen_range(0.5..2.0),
        }
    }
    
    fn evolve(&mut self, dt: f64) {
        let phase = self.amplitude.phase() + self.frequency * dt;
        let mag = self.amplitude.magnitude();
        self.amplitude = Complex::from_polar(mag, phase);
    }
}

/// Relation with complex amplitude and global mode coupling
#[derive(Clone, Debug)]
struct QuantumRelation {
    id: u64,
    endpoints: (u64, u64),
    amplitude: Complex,
    global_coupling: f64,  // How much this relation couples to global mode
}

impl QuantumRelation {
    fn new(id: u64, a: u64, b: u64, eps: f64) -> Self {
        let mut rng = rand::thread_rng();
        let mag = 0.5 + rng.gen_range(-eps..eps);
        let phase = rng.gen_range(0.0..std::f64::consts::TAU);
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            amplitude: Complex::from_polar(mag, phase),
            global_coupling: rng.gen_range(0.3..0.7),
        }
    }
    
    fn strength(&self) -> f64 { self.amplitude.magnitude() }
    fn phase(&self) -> f64 { self.amplitude.phase() }
}

/// Substrate with global modes and complex relations
struct QuantumSubstrate {
    relations: HashMap<u64, QuantumRelation>,
    intersections: HashMap<u64, Vec<u64>>,
    global_modes: Vec<GlobalMode>,
    next_id: u64,
}

impl QuantumSubstrate {
    fn new(n: usize, n_modes: usize, eps: f64) -> Self {
        let mut s = Self {
            relations: HashMap::new(),
            intersections: HashMap::new(),
            global_modes: (0..n_modes).map(|_| GlobalMode::new()).collect(),
            next_id: 0,
        };
        
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        
        let mut rng = rand::thread_rng();
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < 0.15 {
                    s.create_relation(i as u64, j as u64, eps);
                }
            }
        }
        s
    }
    
    fn create_relation(&mut self, a: u64, b: u64, eps: f64) {
        let id = self.next_id;
        self.next_id += 1;
        self.relations.insert(id, QuantumRelation::new(id, a, b, eps));
        self.intersections.entry(a).or_default().push(id);
        self.intersections.entry(b).or_default().push(id);
    }
    
    fn neighbors(&self, id: u64) -> Vec<u64> {
        let Some(r) = self.relations.get(&id) else { return vec![]; };
        let mut n = Vec::new();
        if let Some(v) = self.intersections.get(&r.endpoints.0) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        if let Some(v) = self.intersections.get(&r.endpoints.1) {
            n.extend(v.iter().filter(|&&x| x != id));
        }
        n.sort(); n.dedup(); n
    }
    
    fn evolve(&mut self, dt: f64) {
        // Evolve global modes
        for mode in &mut self.global_modes {
            mode.evolve(dt);
        }
        
        // Compute local differences
        let diffs: HashMap<u64, f64> = self.relations.keys().map(|&id| {
            let r = &self.relations[&id];
            let neighbors = self.neighbors(id);
            let mut total = 0.0;
            let mut count = 0;
            for nid in &neighbors {
                if let Some(nr) = self.relations.get(nid) {
                    total += (r.strength() - nr.strength()).abs();
                    count += 1;
                }
            }
            (id, if count > 0 { total / count as f64 } else { 0.0 })
        }).collect();
        
        // Compute amplitude updates with COMPLEX interference
        let updates: Vec<(u64, Complex)> = self.relations.keys().map(|&id| {
            let r = &self.relations[&id];
            let my_diff = diffs.get(&id).copied().unwrap_or(0.0);
            let neighbors = self.neighbors(id);
            
            let mut delta = Complex::new(0.0, 0.0);
            
            // Local interaction (complex)
            for nid in &neighbors {
                if let Some(nr) = self.relations.get(&nid) {
                    let coupling = 0.1 * r.strength() * nr.strength();
                    
                    // Complex interference term
                    let phase_diff = nr.phase() - r.phase();
                    let interference = Complex::from_polar(coupling, phase_diff);
                    
                    if my_diff > 0.01 {
                        // Amplification with phase
                        let dir = if r.strength() > nr.strength() { 1.0 } else { -1.0 };
                        delta = delta.add(&interference.scale(dir * my_diff));
                    } else {
                        // Synchronization
                        delta = delta.add(&interference.scale(0.1));
                    }
                }
            }
            
            // GLOBAL MODE COUPLING (the key new ingredient)
            for mode in &self.global_modes {
                let coupling = r.global_coupling * 0.05;
                // Relation amplitude interferes with global mode
                let interference = r.amplitude.conjugate().mul(&mode.amplitude);
                delta = delta.add(&interference.scale(coupling));
            }
            
            (id, delta)
        }).collect();
        
        // Apply updates
        for (id, delta) in updates {
            if let Some(r) = self.relations.get_mut(&id) {
                r.amplitude = r.amplitude.add(&delta.scale(dt));
                // Normalize to prevent explosion
                let mag = r.amplitude.magnitude().clamp(0.001, 0.999);
                let phase = r.amplitude.phase();
                r.amplitude = Complex::from_polar(mag, phase);
            }
        }
    }
    
    /// Measure correlation E(a,b) with complex amplitudes
    fn correlation(&self, region_a: &[u64], region_b: &[u64], angle_a: f64, angle_b: f64) -> f64 {
        let mut corr_sum = Complex::new(0.0, 0.0);
        let mut norm = 0.0;
        
        for &ia in region_a {
            for &ib in region_b {
                if let (Some(atoms_a), Some(atoms_b)) = 
                    (self.intersections.get(&ia), self.intersections.get(&ib)) {
                    for &aid in atoms_a {
                        for &bid in atoms_b {
                            if let (Some(ra), Some(rb)) = (self.relations.get(&aid), self.relations.get(&bid)) {
                                // Measurement with complex projection
                                let proj_a = Complex::from_polar(1.0, angle_a);
                                let proj_b = Complex::from_polar(1.0, angle_b);
                                
                                // Correlation = <ψ_a|proj_a> * <ψ_b|proj_b>
                                let meas_a = ra.amplitude.mul(&proj_a.conjugate());
                                let meas_b = rb.amplitude.mul(&proj_b.conjugate());
                                
                                // Product of measurements
                                let product = meas_a.mul(&meas_b);
                                corr_sum = corr_sum.add(&product);
                                norm += ra.strength() * rb.strength();
                            }
                        }
                    }
                }
            }
        }
        
        if norm > 0.001 {
            // Return real part of normalized correlation
            corr_sum.re / norm
        } else {
            0.0
        }
    }
}

/// BELL TEST with complex amplitudes and global modes
fn test_bell(substrate: &QuantumSubstrate) -> (f64, &'static str) {
    let n = substrate.intersections.len();
    if n < 20 { return (0.0, "INSUFFICIENT DATA"); }
    
    let region_a: Vec<u64> = (0..n/4).map(|x| x as u64).collect();
    let region_b: Vec<u64> = (3*n/4..n).map(|x| x as u64).collect();
    
    // Optimal angles for Bell violation
    let a = 0.0;
    let a_prime = std::f64::consts::PI / 2.0;
    let b = std::f64::consts::PI / 4.0;
    let b_prime = 3.0 * std::f64::consts::PI / 4.0;
    
    let e_ab = substrate.correlation(&region_a, &region_b, a, b);
    let e_ab_prime = substrate.correlation(&region_a, &region_b, a, b_prime);
    let e_a_prime_b = substrate.correlation(&region_a, &region_b, a_prime, b);
    let e_a_prime_b_prime = substrate.correlation(&region_a, &region_b, a_prime, b_prime);
    
    let s = (e_ab + e_ab_prime + e_a_prime_b - e_a_prime_b_prime).abs();
    
    let verdict = if s <= 2.0 {
        "CLASSICAL (S ≤ 2)"
    } else if s <= 2.828 {
        "QUANTUM-LIKE (2 < S ≤ 2√2)"
    } else {
        "SUPER-QUANTUM (CHECK ERRORS)"
    };
    
    (s, verdict)
}

/// BORN RULE test with complex amplitudes
fn test_born_rule(substrate: &QuantumSubstrate) -> (f64, bool) {
    let relations: Vec<&QuantumRelation> = substrate.relations.values().collect();
    if relations.len() < 20 { return (0.0, false); }
    
    // Test if P ∝ |amplitude|² (Born rule)
    let mut amplitude_freq: Vec<(f64, f64, f64)> = Vec::new();
    let mut bins: HashMap<i32, (f64, f64, usize)> = HashMap::new(); // (amp_sum, amp_sq_sum, count)
    
    for r in &relations {
        let amp = r.strength();
        let amp_sq = amp * amp;
        let bin = (amp * 20.0) as i32;
        let entry = bins.entry(bin).or_insert((0.0, 0.0, 0));
        entry.0 += amp;
        entry.1 += amp_sq;
        entry.2 += 1;
    }
    
    let total: usize = bins.values().map(|(_, _, c)| c).sum();
    for (_, (amp_sum, amp_sq_sum, count)) in bins {
        let avg_amp = amp_sum / count as f64;
        let avg_amp_sq = amp_sq_sum / count as f64;
        let freq = count as f64 / total as f64;
        amplitude_freq.push((avg_amp, avg_amp_sq, freq));
    }
    
    // Compare linear vs quadratic fit
    let amp_sum: f64 = amplitude_freq.iter().map(|(a, _, _)| *a).sum();
    let amp_sq_sum: f64 = amplitude_freq.iter().map(|(_, a2, _)| *a2).sum();
    
    let mut linear_error = 0.0;
    let mut quadratic_error = 0.0;
    
    for (amp, amp_sq, freq) in &amplitude_freq {
        let linear_pred = amp / amp_sum;
        let quadratic_pred = amp_sq / amp_sq_sum;
        
        linear_error += (freq - linear_pred).abs();
        quadratic_error += (freq - quadratic_pred).abs();
    }
    
    let born_score = if quadratic_error > 0.001 {
        linear_error / quadratic_error
    } else {
        1.0
    };
    
    (born_score, born_score > 1.3)
}

/// Test for non-factorizability (entanglement signature)
fn test_entanglement(substrate: &QuantumSubstrate) -> (f64, bool) {
    let n = substrate.intersections.len();
    if n < 20 { return (0.0, false); }
    
    // Measure if correlations can be explained by product states
    let region_a: Vec<u64> = (0..n/3).map(|x| x as u64).collect();
    let region_b: Vec<u64> = (2*n/3..n).map(|x| x as u64).collect();
    
    // Compute joint correlation
    let mut joint_corr = 0.0;
    let mut count = 0;
    
    for &ia in &region_a {
        for &ib in &region_b {
            if let (Some(atoms_a), Some(atoms_b)) = 
                (substrate.intersections.get(&ia), substrate.intersections.get(&ib)) {
                for &aid in atoms_a {
                    for &bid in atoms_b {
                        if let (Some(ra), Some(rb)) = (substrate.relations.get(&aid), substrate.relations.get(&bid)) {
                            // Joint amplitude
                            let joint = ra.amplitude.mul(&rb.amplitude);
                            joint_corr += joint.magnitude();
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    
    // Compute product of marginals
    let mut marginal_a = Complex::new(0.0, 0.0);
    let mut marginal_b = Complex::new(0.0, 0.0);
    let mut count_a = 0;
    let mut count_b = 0;
    
    for &ia in &region_a {
        if let Some(atoms) = substrate.intersections.get(&ia) {
            for &aid in atoms {
                if let Some(r) = substrate.relations.get(&aid) {
                    marginal_a = marginal_a.add(&r.amplitude);
                    count_a += 1;
                }
            }
        }
    }
    
    for &ib in &region_b {
        if let Some(atoms) = substrate.intersections.get(&ib) {
            for &bid in atoms {
                if let Some(r) = substrate.relations.get(&bid) {
                    marginal_b = marginal_b.add(&r.amplitude);
                    count_b += 1;
                }
            }
        }
    }
    
    if count_a > 0 && count_b > 0 && count > 0 {
        let avg_joint = joint_corr / count as f64;
        let product_marginals = (marginal_a.magnitude() / count_a as f64) 
                              * (marginal_b.magnitude() / count_b as f64);
        
        // Non-factorizability: how much joint differs from product
        let non_fact = if product_marginals > 0.001 {
            (avg_joint - product_marginals).abs() / product_marginals
        } else {
            0.0
        };
        
        (non_fact, non_fact > 0.2)
    } else {
        (0.0, false)
    }
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 13: The Missing Ingredient                        ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Hypothesis: Bell requires:");
    println!("    1. Complex amplitudes (not just real numbers)");
    println!("    2. Global shared state (non-factorizable)");
    println!();
    println!("  Testing with {} global modes and complex phases.\n", 3);

    let trials = 10;
    let n_modes = 3;
    
    let mut bell_results = Vec::new();
    let mut born_results = Vec::new();
    let mut entanglement_results = Vec::new();

    println!("  Running {} trials...\n", trials);

    for t in 0..trials {
        print!("  Trial {}/{}...", t+1, trials);
        
        let mut substrate = QuantumSubstrate::new(100, n_modes, CRITICAL_EPSILON);
        
        // Longer evolution to let global modes influence the system
        for _ in 0..300 { substrate.evolve(0.1); }
        
        let (s, _) = test_bell(&substrate);
        bell_results.push(s);
        
        let (born, _) = test_born_rule(&substrate);
        born_results.push(born);
        
        let (ent, _) = test_entanglement(&substrate);
        entanglement_results.push(ent);
        
        println!(" S={:.3}, Born={:.2}, Ent={:.3}", s, born, ent);
    }

    let avg_s = bell_results.iter().sum::<f64>() / trials as f64;
    let avg_born = born_results.iter().sum::<f64>() / trials as f64;
    let avg_ent = entanglement_results.iter().sum::<f64>() / trials as f64;
    
    let std_s = (bell_results.iter().map(|x| (x - avg_s).powi(2)).sum::<f64>() / trials as f64).sqrt();
    let max_s = bell_results.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("RESULTS WITH COMPLEX AMPLITUDES + GLOBAL MODES");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  BELL PARAMETER S:");
    println!("    Classical bound:  S ≤ 2.000");
    println!("    Tsirelson bound:  S ≤ 2.828");
    println!();
    println!("    QSpace (Exp 12):  S = 0.480 (no global modes, real only)");
    println!("    QSpace (Exp 13):  S = {:.3} ± {:.3}", avg_s, std_s);
    println!("    Maximum observed: S = {:.3}", max_s);
    println!();

    if avg_s > 2.0 {
        println!("    ★★★ BELL VIOLATION DETECTED! ★★★");
        println!("    The missing ingredient was found!");
    } else if avg_s > 1.5 {
        println!("    ⚠ APPROACHING CLASSICAL BOUND");
        println!("    Significant improvement from Exp 12.");
    } else if avg_s > 0.6 {
        println!("    → IMPROVEMENT from Exp 12 (was 0.480)");
    } else {
        println!("    ○ NO SIGNIFICANT CHANGE");
    }

    println!("\n  BORN RULE (P ∝ |Δ|²):");
    println!("    QSpace (Exp 12):  1.00 (no quadratic scaling)");
    println!("    QSpace (Exp 13):  {:.2}", avg_born);
    println!();
    
    if avg_born > 1.5 {
        println!("    ✓ BORN-LIKE BEHAVIOR EMERGING");
    } else if avg_born > 1.2 {
        println!("    ⚠ WEAK BORN-LIKE TENDENCY");
    } else {
        println!("    ○ NO BORN RULE");
    }

    println!("\n  NON-FACTORIZABILITY (Entanglement proxy):");
    println!("    Score: {:.3}", avg_ent);
    println!();
    
    if avg_ent > 0.3 {
        println!("    ✓ SIGNIFICANT NON-FACTORIZABILITY");
        println!("    Joint state ≠ product of marginals");
    } else if avg_ent > 0.1 {
        println!("    ⚠ WEAK NON-FACTORIZABILITY");
    } else {
        println!("    ○ FACTORIZABLE (classical)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("COMPARISON: BEFORE vs AFTER");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────────┬────────────┬────────────┬─────────────┐");
    println!("  │ Metric              │ Exp 12     │ Exp 13     │ Change      │");
    println!("  ├─────────────────────┼────────────┼────────────┼─────────────┤");
    println!("  │ Bell S              │ 0.480      │ {:.3}      │ {:+.1}%      │", 
        avg_s, (avg_s - 0.480) / 0.480 * 100.0);
    println!("  │ Born score          │ 1.00       │ {:.2}       │ {:+.1}%      │", 
        avg_born, (avg_born - 1.0) / 1.0 * 100.0);
    println!("  │ Non-factorizability │ ~0         │ {:.3}      │ NEW         │", avg_ent);
    println!("  └─────────────────────┴────────────┴────────────┴─────────────┘");

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let bell_improved = avg_s > 0.6;
    let born_improved = avg_born > 1.1;
    let has_entanglement = avg_ent > 0.1;

    if avg_s > 2.0 {
        println!("  ★★★ BREAKTHROUGH: BELL VIOLATION ★★★");
        println!();
        println!("  The missing ingredients were:");
        println!("    1. Complex amplitudes (phase interference)");
        println!("    2. Global shared modes (non-local correlations)");
        println!();
        println!("  This suggests QSpace CAN produce quantum-like correlations");
        println!("  when the right mathematical structure is present.");
    } else if bell_improved || born_improved || has_entanglement {
        println!("  ⚠ PARTIAL PROGRESS");
        println!();
        println!("  Adding complex amplitudes and global modes:");
        if bell_improved { println!("    • Increased Bell parameter"); }
        if born_improved { println!("    • Improved Born-like scaling"); }
        if has_entanglement { println!("    • Introduced non-factorizability"); }
        println!();
        println!("  But Bell violation (S > 2) not yet achieved.");
        println!();
        println!("  Possible next steps:");
        println!("    • Stronger global mode coupling");
        println!("    • More modes (richer entanglement structure)");
        println!("    • Contextual measurements");
    } else {
        println!("  ✗ NO SIGNIFICANT IMPROVEMENT");
        println!();
        println!("  Complex amplitudes and global modes alone");
        println!("  do not produce Bell violation.");
        println!();
        println!("  The missing ingredient may be something else entirely.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE QUESTION REMAINS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  What distinguishes quantum correlations from");
    println!("  complex classical correlations?");
    println!();
    println!("  QSpace has found:");
    println!("    ✓ Critical dynamics");
    println!("    ✓ Interference");
    println!("    ✓ Non-commutativity");
    println!("    ✓ Emergent geometry");
    if has_entanglement { println!("    ✓ Non-factorizability"); }
    println!();
    println!("  But not yet:");
    if avg_s <= 2.0 { println!("    ○ Bell violation (S > 2)"); }
    if avg_born <= 1.3 { println!("    ○ Born rule (P ∝ |Δ|²)"); }
    println!();
    println!("  The search continues.");
}
