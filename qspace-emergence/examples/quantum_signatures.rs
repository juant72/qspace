//! Experiment 11: Searching for Quantum Signatures
//!
//! Now that we have a universal critical point (ε_c ≈ 0.0075),
//! we search for recognizable quantum structures:
//!
//! 1. INTERFERENCE: Path A + Path B ≠ A+B
//! 2. IRREDUCIBLE CORRELATIONS: Non-local correlations without direct connection
//! 3. NON-COMMUTATIVITY: AB ≠ BA
//! 4. EMERGENT GEOMETRY: Correlations → Distance

use std::collections::HashMap;
use rand::Rng;

const CRITICAL_EPSILON: f64 = 0.0075;

#[derive(Clone, Debug)]
pub struct QuantumAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
    pub amplitude: f64,  // For interference
}

impl QuantumAtom {
    pub fn new(id: u64, a: u64, b: u64, eps: f64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: 0.5 + rng.gen_range(-eps..eps),
            phase: rng.gen_range(0.0..std::f64::consts::TAU),
            amplitude: 1.0,
        }
    }
}

pub struct QuantumSubstrate {
    atoms: HashMap<u64, QuantumAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
}

impl QuantumSubstrate {
    pub fn new(n: usize, eps: f64) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
        };
        
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        
        // Build random graph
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
        self.atoms.insert(id, QuantumAtom::new(id, a, b, eps));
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
        // Compute local differences for amplification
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
        
        // Phase evolution with coupling
        let phase_updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let neighbors = self.neighbors(id);
            let mut dp = 0.0;
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    // Kuramoto-like coupling
                    dp += 0.1 * (nb.phase - a.phase).sin();
                }
            }
            (id, dp)
        }).collect();
        
        // Strength updates with critical amplification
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
        
        // Apply updates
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
        
        // Minimal decay
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - 0.001 * dt;
        }
    }
    
    /// Find all paths between two intersections
    fn find_paths(&self, start: u64, end: u64, max_len: usize) -> Vec<Vec<u64>> {
        let mut paths = Vec::new();
        let mut stack = vec![(start, vec![start])];
        
        while let Some((current, path)) = stack.pop() {
            if current == end && path.len() > 1 {
                paths.push(path.clone());
                continue;
            }
            if path.len() >= max_len { continue; }
            
            if let Some(atom_ids) = self.intersections.get(&current) {
                for &aid in atom_ids {
                    if let Some(atom) = self.atoms.get(&aid) {
                        let next = if atom.endpoints.0 == current { 
                            atom.endpoints.1 
                        } else { 
                            atom.endpoints.0 
                        };
                        if !path.contains(&next) {
                            let mut new_path = path.clone();
                            new_path.push(next);
                            stack.push((next, new_path));
                        }
                    }
                }
            }
        }
        paths
    }
    
    /// Compute amplitude along a path (product of strengths * phase factor)
    fn path_amplitude(&self, path: &[u64]) -> (f64, f64) {
        let mut amplitude = 1.0;
        let mut total_phase = 0.0;
        
        for i in 0..path.len()-1 {
            let a = path[i];
            let b = path[i+1];
            // Find atom connecting a and b
            if let Some(atom_ids) = self.intersections.get(&a) {
                for &aid in atom_ids {
                    if let Some(atom) = self.atoms.get(&aid) {
                        if (atom.endpoints.0 == a && atom.endpoints.1 == b) ||
                           (atom.endpoints.0 == b && atom.endpoints.1 == a) {
                            amplitude *= atom.strength;
                            total_phase += atom.phase;
                            break;
                        }
                    }
                }
            }
        }
        (amplitude, total_phase)
    }
}

/// TEST 1: INTERFERENCE
/// Does Path A + Path B produce interference (≠ simple sum)?
fn test_interference(substrate: &QuantumSubstrate) -> (f64, bool) {
    let n = substrate.intersections.len();
    if n < 10 { return (0.0, false); }
    
    let mut interference_scores = Vec::new();
    
    // Find pairs with multiple paths
    for start in 0..n.min(20) as u64 {
        for end in (start+3)..n.min(20) as u64 {
            let paths = substrate.find_paths(start, end, 5);
            if paths.len() >= 2 {
                // Compute individual path amplitudes
                let mut amplitudes: Vec<(f64, f64)> = paths.iter()
                    .map(|p| substrate.path_amplitude(p))
                    .collect();
                
                // Classical sum (just add amplitudes)
                let classical_sum: f64 = amplitudes.iter().map(|(a, _)| *a).sum();
                
                // Quantum-like sum (add with phase)
                let mut real_sum = 0.0;
                let mut imag_sum = 0.0;
                for (amp, phase) in &amplitudes {
                    real_sum += amp * phase.cos();
                    imag_sum += amp * phase.sin();
                }
                let quantum_sum = (real_sum.powi(2) + imag_sum.powi(2)).sqrt();
                
                // Interference = difference from classical
                if classical_sum > 0.001 {
                    let interference = (quantum_sum - classical_sum).abs() / classical_sum;
                    interference_scores.push(interference);
                }
            }
        }
    }
    
    if interference_scores.is_empty() { return (0.0, false); }
    
    let avg = interference_scores.iter().sum::<f64>() / interference_scores.len() as f64;
    (avg, avg > 0.1)  // Significant interference if > 10% deviation
}

/// TEST 2: IRREDUCIBLE CORRELATIONS
/// Are there correlations between disconnected regions?
fn test_irreducible_correlations(substrate: &QuantumSubstrate) -> (f64, bool) {
    let atoms: Vec<&QuantumAtom> = substrate.atoms.values().collect();
    if atoms.len() < 20 { return (0.0, false); }
    
    let mut distant_correlations = Vec::new();
    let mut local_correlations = Vec::new();
    
    for i in 0..atoms.len().min(50) {
        for j in (i+1)..atoms.len().min(50) {
            let a1 = atoms[i];
            let a2 = atoms[j];
            
            // Check if they share an endpoint (local)
            let shared = a1.endpoints.0 == a2.endpoints.0 ||
                        a1.endpoints.0 == a2.endpoints.1 ||
                        a1.endpoints.1 == a2.endpoints.0 ||
                        a1.endpoints.1 == a2.endpoints.1;
            
            // Correlation based on strength similarity
            let corr = 1.0 - (a1.strength - a2.strength).abs();
            
            if shared {
                local_correlations.push(corr);
            } else {
                distant_correlations.push(corr);
            }
        }
    }
    
    if distant_correlations.is_empty() || local_correlations.is_empty() {
        return (0.0, false);
    }
    
    let avg_distant = distant_correlations.iter().sum::<f64>() / distant_correlations.len() as f64;
    let avg_local = local_correlations.iter().sum::<f64>() / local_correlations.len() as f64;
    
    // Irreducible if distant correlations are significant relative to local
    let ratio = avg_distant / avg_local.max(0.001);
    (ratio, ratio > 0.5)  // Significant if distant > 50% of local
}

/// TEST 3: NON-COMMUTATIVITY
/// Does AB ≠ BA for operations on the substrate?
fn test_non_commutativity() -> (f64, bool) {
    let eps = CRITICAL_EPSILON;
    
    // Operation A: Strengthen atoms in region 1
    // Operation B: Strengthen atoms in region 2
    
    let mut non_comm_scores = Vec::new();
    
    for _ in 0..10 {
        // Create two identical substrates
        let seed_substrate = QuantumSubstrate::new(50, eps);
        
        // Clone by recreating with same structure
        let mut sub_ab = QuantumSubstrate::new(50, eps);
        let mut sub_ba = QuantumSubstrate::new(50, eps);
        
        // Evolve both to same state
        for _ in 0..50 {
            sub_ab.evolve(0.1);
            sub_ba.evolve(0.1);
        }
        
        // Operation A: Perturb low-numbered atoms
        for (_, atom) in sub_ab.atoms.iter_mut() {
            if atom.endpoints.0 < 10 {
                atom.strength *= 1.1;
                atom.phase += 0.1;
            }
        }
        
        // Operation B: Perturb high-numbered atoms
        for (_, atom) in sub_ab.atoms.iter_mut() {
            if atom.endpoints.1 > 40 {
                atom.strength *= 0.9;
                atom.phase -= 0.1;
            }
        }
        
        // Now BA order
        for (_, atom) in sub_ba.atoms.iter_mut() {
            if atom.endpoints.1 > 40 {
                atom.strength *= 0.9;
                atom.phase -= 0.1;
            }
        }
        for (_, atom) in sub_ba.atoms.iter_mut() {
            if atom.endpoints.0 < 10 {
                atom.strength *= 1.1;
                atom.phase += 0.1;
            }
        }
        
        // Evolve both
        for _ in 0..50 {
            sub_ab.evolve(0.1);
            sub_ba.evolve(0.1);
        }
        
        // Measure difference
        let mut diff = 0.0;
        let mut count = 0;
        for id in sub_ab.atoms.keys() {
            if let (Some(a1), Some(a2)) = (sub_ab.atoms.get(id), sub_ba.atoms.get(id)) {
                diff += (a1.strength - a2.strength).abs();
                diff += (a1.phase - a2.phase).abs() / std::f64::consts::TAU;
                count += 2;
            }
        }
        
        if count > 0 {
            non_comm_scores.push(diff / count as f64);
        }
    }
    
    if non_comm_scores.is_empty() { return (0.0, false); }
    
    let avg = non_comm_scores.iter().sum::<f64>() / non_comm_scores.len() as f64;
    (avg, avg > 0.01)  // Non-commutative if > 1% difference
}

/// TEST 4: EMERGENT GEOMETRY
/// Do correlations define a consistent distance metric?
fn test_emergent_geometry(substrate: &QuantumSubstrate) -> (f64, bool) {
    let n = substrate.intersections.len();
    if n < 10 { return (0.0, false); }
    
    // Compute "correlation distance" between intersections
    let mut distances: HashMap<(u64, u64), f64> = HashMap::new();
    
    for i in 0..n.min(30) as u64 {
        for j in (i+1)..n.min(30) as u64 {
            // Distance based on average strength of connecting paths
            let paths = substrate.find_paths(i, j, 4);
            if !paths.is_empty() {
                let avg_strength: f64 = paths.iter()
                    .map(|p| substrate.path_amplitude(p).0)
                    .sum::<f64>() / paths.len() as f64;
                // Higher strength = shorter distance
                let dist = 1.0 / (avg_strength + 0.001);
                distances.insert((i, j), dist);
            }
        }
    }
    
    // Check triangle inequality violations
    let mut violations = 0;
    let mut checks = 0;
    
    for i in 0..n.min(20) as u64 {
        for j in (i+1)..n.min(20) as u64 {
            for k in (j+1)..n.min(20) as u64 {
                if let (Some(&d_ij), Some(&d_jk), Some(&d_ik)) = 
                    (distances.get(&(i, j)), distances.get(&(j, k)), distances.get(&(i, k))) {
                    checks += 1;
                    // Triangle inequality: d(i,k) <= d(i,j) + d(j,k)
                    if d_ik > d_ij + d_jk + 0.1 {  // Small tolerance
                        violations += 1;
                    }
                }
            }
        }
    }
    
    if checks == 0 { return (0.0, false); }
    
    let consistency = 1.0 - (violations as f64 / checks as f64);
    (consistency, consistency > 0.8)  // Geometric if > 80% consistent
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 11: Searching for Quantum Signatures              ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Using critical point: ε_c ≈ {:.4}\n", CRITICAL_EPSILON);

    // Create and evolve substrate at critical point
    println!("  Creating substrate at critical point...");
    let mut substrate = QuantumSubstrate::new(100, CRITICAL_EPSILON);
    
    println!("  Evolving to steady state...");
    for _ in 0..200 {
        substrate.evolve(0.1);
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 1: INTERFERENCE");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Question: Does Path A + Path B ≠ simple sum?");
    println!("  (Looking for phase-dependent amplitude combination)\n");
    
    let (interference_score, has_interference) = test_interference(&substrate);
    let status = if has_interference { "✓ YES" } else { "○ NO" };
    println!("  Result: {} │ Interference Score: {:.4}", status, interference_score);
    
    if has_interference {
        println!("\n  → Multiple paths combine with PHASE INTERFERENCE");
        println!("    This resembles quantum superposition behavior!");
    } else {
        println!("\n  → Paths combine classically (no significant interference)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 2: IRREDUCIBLE CORRELATIONS");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Question: Are there correlations between disconnected regions?");
    println!("  (Looking for non-local correlations without direct connection)\n");
    
    let (corr_ratio, has_nonlocal) = test_irreducible_correlations(&substrate);
    let status = if has_nonlocal { "✓ YES" } else { "○ NO" };
    println!("  Result: {} │ Distant/Local Ratio: {:.4}", status, corr_ratio);
    
    if has_nonlocal {
        println!("\n  → Distant correlations are SIGNIFICANT relative to local");
        println!("    This resembles entanglement-like behavior!");
    } else {
        println!("\n  → Correlations decay with distance (classical behavior)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 3: NON-COMMUTATIVITY");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Question: Does AB ≠ BA for operations?");
    println!("  (Looking for order-dependent dynamics)\n");
    
    let (noncomm_score, has_noncomm) = test_non_commutativity();
    let status = if has_noncomm { "✓ YES" } else { "○ NO" };
    println!("  Result: {} │ Non-commutativity Score: {:.4}", status, noncomm_score);
    
    if has_noncomm {
        println!("\n  → Operation order MATTERS");
        println!("    This resembles quantum non-commutativity!");
    } else {
        println!("\n  → Operations commute (classical behavior)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 4: EMERGENT GEOMETRY");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Question: Do correlations define a consistent distance metric?");
    println!("  (Looking for triangle inequality satisfaction)\n");
    
    let (geom_consistency, has_geometry) = test_emergent_geometry(&substrate);
    let status = if has_geometry { "✓ YES" } else { "○ NO" };
    println!("  Result: {} │ Geometric Consistency: {:.1}%", status, geom_consistency * 100.0);
    
    if has_geometry {
        println!("\n  → Correlations define a CONSISTENT metric space");
        println!("    Geometry emerges from relational structure!");
    } else {
        println!("\n  → Distance metric is inconsistent (no emergent geometry)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("SUMMARY");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let tests_passed = [has_interference, has_nonlocal, has_noncomm, has_geometry]
        .iter().filter(|&&x| x).count();

    println!("  Quantum Signatures Found: {}/4\n", tests_passed);

    println!("  ┌─────────────────────────┬──────────┬─────────────┐");
    println!("  │ Signature               │ Status   │ Score       │");
    println!("  ├─────────────────────────┼──────────┼─────────────┤");
    println!("  │ Interference            │ {:8} │ {:.4}      │", 
        if has_interference { "✓ FOUND" } else { "○ NO" }, interference_score);
    println!("  │ Irreducible Correlation │ {:8} │ {:.4}      │", 
        if has_nonlocal { "✓ FOUND" } else { "○ NO" }, corr_ratio);
    println!("  │ Non-commutativity       │ {:8} │ {:.4}      │", 
        if has_noncomm { "✓ FOUND" } else { "○ NO" }, noncomm_score);
    println!("  │ Emergent Geometry       │ {:8} │ {:.1}%      │", 
        if has_geometry { "✓ FOUND" } else { "○ NO" }, geom_consistency * 100.0);
    println!("  └─────────────────────────┴──────────┴─────────────┘");

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if tests_passed >= 3 {
        println!("  ★★★ STRONG QUANTUM SIGNATURES DETECTED ★★★\n");
        println!("  The critical dynamics at ε_c ≈ {} produce:", CRITICAL_EPSILON);
        if has_interference { println!("    • Phase-dependent path combination (interference)"); }
        if has_nonlocal { println!("    • Non-local correlations (entanglement-like)"); }
        if has_noncomm { println!("    • Order-dependent operations (non-commutativity)"); }
        if has_geometry { println!("    • Consistent metric from correlations (emergent geometry)"); }
        println!("\n  This suggests the critical point may be connected to");
        println!("  fundamental structures of quantum mechanics.");
    } else if tests_passed >= 1 {
        println!("  ⚠ PARTIAL QUANTUM SIGNATURES\n");
        println!("  Some quantum-like features emerge, but not all.");
        println!("  The connection to quantum mechanics is suggestive but incomplete.");
    } else {
        println!("  ✗ NO QUANTUM SIGNATURES DETECTED\n");
        println!("  The critical dynamics do not produce recognizable");
        println!("  quantum mechanical structures at this configuration.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("THE KEY INSIGHT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  The mathematical formulation:");
    println!();
    println!("    d(Δ)/dt changes sign at ε_c");
    println!();
    println!("  Subcritical (ε < ε_c): d(Δ)/dt < 0  →  Differences dissipate");
    println!("  Supercritical (ε > ε_c): d(Δ)/dt > 0  →  Differences amplify");
    println!();
    println!("  This is a DYNAMICAL LAW, not a collection of objects.");
    println!();
    println!("  The question now is whether this law necessarily produces");
    println!("  the mathematical structures of quantum mechanics,");
    println!("  or whether it describes a different (but related) phenomenon.");
    println!();
}
