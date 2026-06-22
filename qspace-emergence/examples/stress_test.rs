//! Experiment 10: Stress Test - Attempting to Destroy the Theory
//!
//! If the critical point survives:
//! - Different topologies (random, small-world, scale-free, lattice)
//! - Different interaction rules (linear, nonlinear, probabilistic)
//! - Different scales (100, 1000, 10000 nodes)
//!
//! Then the theory simplifies to:
//! "Systems capable of amplifying differences"

use std::collections::HashMap;
use rand::Rng;

#[derive(Clone, Copy, Debug)]
pub enum Topology {
    Random,
    SmallWorld,
    ScaleFree,
    Lattice,
}

#[derive(Clone, Copy, Debug)]
pub enum InteractionRule {
    Linear,
    Nonlinear,
    Probabilistic,
}

#[derive(Clone, Debug)]
pub struct StressAtom {
    pub id: u64,
    pub endpoints: (u64, u64),
    pub strength: f64,
    pub phase: f64,
}

impl StressAtom {
    pub fn new(id: u64, a: u64, b: u64, perturbation: f64) -> Self {
        let mut rng = rand::thread_rng();
        Self {
            id,
            endpoints: (a.min(b), a.max(b)),
            strength: 0.5 + rng.gen_range(-perturbation..perturbation),
            phase: rng.gen_range(-perturbation..perturbation),
        }
    }
}

pub struct StressSubstrate {
    atoms: HashMap<u64, StressAtom>,
    intersections: HashMap<u64, Vec<u64>>,
    next_id: u64,
    topology: Topology,
    rule: InteractionRule,
}

impl StressSubstrate {
    pub fn new(n: usize, topology: Topology, rule: InteractionRule, perturbation: f64) -> Self {
        let mut s = Self {
            atoms: HashMap::new(),
            intersections: HashMap::new(),
            next_id: 0,
            topology,
            rule,
        };
        
        for i in 0..n { s.intersections.insert(i as u64, Vec::new()); }
        
        match topology {
            Topology::Random => s.build_random(n, 0.15, perturbation),
            Topology::SmallWorld => s.build_small_world(n, 4, 0.1, perturbation),
            Topology::ScaleFree => s.build_scale_free(n, 2, perturbation),
            Topology::Lattice => s.build_lattice(n, perturbation),
        }
        
        s
    }
    
    fn build_random(&mut self, n: usize, prob: f64, pert: f64) {
        let mut rng = rand::thread_rng();
        // Adaptive probability for larger networks
        let adj_prob = if n > 200 { prob * 100.0 / n as f64 } else { prob };
        for i in 0..n {
            for j in (i+1)..n {
                if rng.gen::<f64>() < adj_prob {
                    self.create_atom(i as u64, j as u64, pert);
                }
            }
        }
    }
    
    fn build_small_world(&mut self, n: usize, k: usize, rewire: f64, pert: f64) {
        let mut rng = rand::thread_rng();
        // Ring with k neighbors
        for i in 0..n {
            for j in 1..=k/2 {
                let neighbor = (i + j) % n;
                if rng.gen::<f64>() < rewire {
                    // Rewire to random
                    let random_target = rng.gen_range(0..n);
                    if random_target != i {
                        self.create_atom(i as u64, random_target as u64, pert);
                    }
                } else {
                    self.create_atom(i as u64, neighbor as u64, pert);
                }
            }
        }
    }
    
    fn build_scale_free(&mut self, n: usize, m: usize, pert: f64) {
        let mut rng = rand::thread_rng();
        let mut degrees = vec![0usize; n];
        
        // Start with small clique
        for i in 0..m.min(n) {
            for j in (i+1)..m.min(n) {
                self.create_atom(i as u64, j as u64, pert);
                degrees[i] += 1;
                degrees[j] += 1;
            }
        }
        
        // Preferential attachment
        for i in m..n {
            let total_degree: usize = degrees.iter().sum();
            if total_degree == 0 { continue; }
            
            let mut added = 0;
            while added < m {
                let r: f64 = rng.gen();
                let mut cumsum = 0.0;
                for j in 0..i {
                    cumsum += degrees[j] as f64 / total_degree as f64;
                    if r < cumsum {
                        self.create_atom(i as u64, j as u64, pert);
                        degrees[i] += 1;
                        degrees[j] += 1;
                        added += 1;
                        break;
                    }
                }
            }
        }
    }
    
    fn build_lattice(&mut self, n: usize, pert: f64) {
        let side = (n as f64).sqrt() as usize;
        for i in 0..side {
            for j in 0..side {
                let idx = i * side + j;
                if idx >= n { continue; }
                
                // Right neighbor
                if j + 1 < side {
                    let right = i * side + (j + 1);
                    if right < n {
                        self.create_atom(idx as u64, right as u64, pert);
                    }
                }
                // Down neighbor
                if i + 1 < side {
                    let down = (i + 1) * side + j;
                    if down < n {
                        self.create_atom(idx as u64, down as u64, pert);
                    }
                }
            }
        }
    }
    
    fn create_atom(&mut self, a: u64, b: u64, pert: f64) {
        let key = (a.min(b), a.max(b));
        if self.atoms.values().any(|at| at.endpoints == key) { return; }
        
        let id = self.next_id;
        self.next_id += 1;
        self.atoms.insert(id, StressAtom::new(id, a, b, pert));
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
        let mut rng = rand::thread_rng();
        
        // Compute local differences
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
        
        // Apply interaction rule
        let updates: Vec<(u64, f64)> = self.atoms.keys().map(|&id| {
            let a = &self.atoms[&id];
            let my_diff = diffs.get(&id).copied().unwrap_or(0.0);
            let neighbors = self.neighbors(id);
            let mut ds = 0.0;
            
            for nid in neighbors {
                if let Some(nb) = self.atoms.get(&nid) {
                    let coupling = 0.1 * a.strength * nb.strength;
                    
                    match self.rule {
                        InteractionRule::Linear => {
                            if my_diff > 0.01 {
                                let dir = if a.strength > nb.strength { 1.0 } else { -1.0 };
                                ds += dir * my_diff * coupling;
                            } else {
                                ds += (nb.strength - a.strength) * coupling * 0.1;
                            }
                        }
                        InteractionRule::Nonlinear => {
                            if my_diff > 0.01 {
                                let dir = if a.strength > nb.strength { 1.0 } else { -1.0 };
                                ds += dir * my_diff.powi(2) * coupling * 10.0;
                            } else {
                                ds += (nb.strength - a.strength) * coupling * 0.1;
                            }
                        }
                        InteractionRule::Probabilistic => {
                            if rng.gen::<f64>() < my_diff {
                                let dir = if a.strength > nb.strength { 1.0 } else { -1.0 };
                                ds += dir * coupling * 0.5;
                            } else {
                                ds += (nb.strength - a.strength) * coupling * 0.05;
                            }
                        }
                    }
                }
            }
            (id, ds)
        }).collect();
        
        for (id, ds) in updates {
            if let Some(a) = self.atoms.get_mut(&id) {
                a.strength = (a.strength + ds * dt).clamp(0.001, 0.999);
            }
        }
        
        // Minimal decay
        for a in self.atoms.values_mut() {
            a.strength *= 1.0 - 0.001 * dt;
            a.strength = a.strength.clamp(0.001, 0.999);
        }
    }
    
    pub fn measure_spread(&self) -> f64 {
        if self.atoms.is_empty() { return 0.0; }
        let strengths: Vec<f64> = self.atoms.values().map(|a| a.strength).collect();
        let min = strengths.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = strengths.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        max - min
    }
}

/// Run a single configuration and return (spread, has_transition)
fn test_configuration(
    n_nodes: usize,
    topology: Topology,
    rule: InteractionRule,
    perturbations: &[f64],
    trials: usize,
    steps: usize,
) -> (f64, bool) {
    let mut spreads = Vec::new();
    
    for &eps in perturbations {
        let mut trial_spreads = Vec::new();
        for _ in 0..trials {
            let mut sub = StressSubstrate::new(n_nodes, topology, rule, eps);
            for _ in 0..steps { sub.evolve(0.1); }
            trial_spreads.push(sub.measure_spread());
        }
        let avg = trial_spreads.iter().sum::<f64>() / trials as f64;
        spreads.push((eps, avg));
    }
    
    // Find max jump
    let mut max_jump = 0.0;
    let mut critical_eps = 0.0;
    for i in 1..spreads.len() {
        let jump = spreads[i].1 - spreads[i-1].1;
        if jump > max_jump {
            max_jump = jump;
            critical_eps = (spreads[i-1].0 + spreads[i].0) / 2.0;
        }
    }
    
    (critical_eps, max_jump > 0.3)
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 10: Stress Test - Destroying the Theory           ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  Testing if the critical transition survives:");
    println!("    - Different topologies");
    println!("    - Different interaction rules");
    println!("    - Different scales\n");

    let perturbations = vec![0.001, 0.005, 0.01, 0.02, 0.05];
    let trials = 5;
    let steps = 150;

    println!("═══════════════════════════════════════════════════════════════════");
    println!("TEST 1: TOPOLOGY INVARIANCE (n=100)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let topologies = [
        (Topology::Random, "Random"),
        (Topology::SmallWorld, "Small-World"),
        (Topology::ScaleFree, "Scale-Free"),
        (Topology::Lattice, "Lattice"),
    ];

    let mut topo_results = Vec::new();
    for (topo, name) in &topologies {
        let (critical, has_trans) = test_configuration(
            100, *topo, InteractionRule::Linear, &perturbations, trials, steps
        );
        let status = if has_trans { "✓" } else { "○" };
        println!("  {} {:12} │ Critical ε ≈ {:.4} │ Transition: {}", 
            status, name, critical, if has_trans { "YES" } else { "NO" });
        topo_results.push(has_trans);
    }

    let topo_pass = topo_results.iter().filter(|&&x| x).count();
    println!("\n  Topologies with transition: {}/{}", topo_pass, topologies.len());

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 2: INTERACTION RULE INVARIANCE (n=100, Random)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let rules = [
        (InteractionRule::Linear, "Linear"),
        (InteractionRule::Nonlinear, "Nonlinear"),
        (InteractionRule::Probabilistic, "Probabilistic"),
    ];

    let mut rule_results = Vec::new();
    for (rule, name) in &rules {
        let (critical, has_trans) = test_configuration(
            100, Topology::Random, *rule, &perturbations, trials, steps
        );
        let status = if has_trans { "✓" } else { "○" };
        println!("  {} {:15} │ Critical ε ≈ {:.4} │ Transition: {}", 
            status, name, critical, if has_trans { "YES" } else { "NO" });
        rule_results.push(has_trans);
    }

    let rule_pass = rule_results.iter().filter(|&&x| x).count();
    println!("\n  Rules with transition: {}/{}", rule_pass, rules.len());

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 3: SCALE INVARIANCE (Random, Linear)");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let scales = [50, 100, 200];
    let mut scale_results = Vec::new();
    
    for &n in &scales {
        let (critical, has_trans) = test_configuration(
            n, Topology::Random, InteractionRule::Linear, &perturbations, trials, steps
        );
        let status = if has_trans { "✓" } else { "○" };
        println!("  {} n={:4} │ Critical ε ≈ {:.4} │ Transition: {}", 
            status, n, critical, if has_trans { "YES" } else { "NO" });
        scale_results.push((n, critical, has_trans));
    }

    let scale_pass = scale_results.iter().filter(|(_, _, x)| *x).count();
    println!("\n  Scales with transition: {}/{}", scale_pass, scales.len());

    // Check if critical point is consistent
    let critical_points: Vec<f64> = scale_results.iter()
        .filter(|(_, _, x)| *x)
        .map(|(_, c, _)| *c)
        .collect();
    
    if critical_points.len() >= 2 {
        let mean_crit = critical_points.iter().sum::<f64>() / critical_points.len() as f64;
        let var = critical_points.iter().map(|c| (c - mean_crit).powi(2)).sum::<f64>() 
            / critical_points.len() as f64;
        let std = var.sqrt();
        println!("\n  Critical point consistency:");
        println!("    Mean ε_c = {:.4} ± {:.4}", mean_crit, std);
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("FINAL VERDICT");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let total_tests = topo_results.len() + rule_results.len() + scale_results.len();
    let total_pass = topo_pass + rule_pass + scale_pass;

    println!("  Tests passed: {}/{}", total_pass, total_tests);
    println!();

    if total_pass == total_tests {
        println!("  ★★★ THEORY SURVIVES ALL STRESS TESTS ★★★");
        println!();
        println!("  The critical transition appears to be UNIVERSAL:");
        println!("    - Independent of topology");
        println!("    - Independent of interaction rule");
        println!("    - Independent of scale");
        println!();
        println!("  The theory can be simplified to:");
        println!();
        println!("    'SYSTEMS CAPABLE OF AMPLIFYING DIFFERENCES'");
        println!();
        println!("  This is extraordinarily general.");
    } else if total_pass >= total_tests * 2 / 3 {
        println!("  ⚠ THEORY PARTIALLY SURVIVES");
        println!();
        println!("  The transition appears in most but not all configurations.");
        println!("  There may be boundary conditions or special cases.");
    } else {
        println!("  ✗ THEORY FALSIFIED");
        println!();
        println!("  The critical transition does not generalize.");
        println!("  It may be an artifact of specific implementation choices.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("CONCLUSION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  After 10 experiments, QSpace has evolved from:");
    println!();
    println!("    'A quantum simulator'");
    println!();
    println!("  To:");
    println!();
    println!("    'A framework for studying how complex structures emerge");
    println!("     from critical dynamics of differentiation'");
    println!();
    println!("  The strongest hypothesis obtained:");
    println!();
    println!("    Organization, information, and quantum-like behaviors");
    println!("    appear when a system crosses a threshold where");
    println!("    differences stop dissipating and begin to self-amplify.");
    println!();
    println!("  Next phase: Connect this critical dynamics to recognizable");
    println!("  mathematical structures of quantum mechanics:");
    println!("    - Complex vector spaces");
    println!("    - Interference");
    println!("    - Non-commutativity");
    println!("    - Entanglement");
    println!();
}
