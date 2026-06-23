//! Experiment 14: Singlet States + Contextual Measurements
//!
//! The DEFINITIVE test for Bell violation.
//!
//! Key insight: Bell violation requires:
//! 1. Entangled states (|01⟩ - |10⟩)/√2 - the SINGLET
//! 2. Contextual measurements (outcome depends on what else is measured)
//! 3. Non-local correlations that CANNOT be explained by shared variables
//!
//! This experiment explicitly constructs singlet-like states and
//! implements proper CHSH measurements.

use std::f64::consts::{PI, SQRT_2};
use rand::Rng;

/// Complex number
#[derive(Clone, Copy, Debug)]
struct C {
    re: f64,
    im: f64,
}

impl C {
    fn new(re: f64, im: f64) -> Self { Self { re, im } }
    fn zero() -> Self { Self { re: 0.0, im: 0.0 } }
    fn one() -> Self { Self { re: 1.0, im: 0.0 } }
    fn i() -> Self { Self { re: 0.0, im: 1.0 } }
    fn from_polar(r: f64, theta: f64) -> Self {
        Self { re: r * theta.cos(), im: r * theta.sin() }
    }
    fn conj(&self) -> Self { Self { re: self.re, im: -self.im } }
    fn norm_sq(&self) -> f64 { self.re * self.re + self.im * self.im }
    fn norm(&self) -> f64 { self.norm_sq().sqrt() }
    fn add(&self, o: &Self) -> Self { Self { re: self.re + o.re, im: self.im + o.im } }
    fn sub(&self, o: &Self) -> Self { Self { re: self.re - o.re, im: self.im - o.im } }
    fn mul(&self, o: &Self) -> Self {
        Self {
            re: self.re * o.re - self.im * o.im,
            im: self.re * o.im + self.im * o.re,
        }
    }
    fn scale(&self, s: f64) -> Self { Self { re: self.re * s, im: self.im * s } }
}

/// Two-qubit state vector |ψ⟩ = α|00⟩ + β|01⟩ + γ|10⟩ + δ|11⟩
#[derive(Clone, Debug)]
struct TwoQubitState {
    amp: [C; 4],  // |00⟩, |01⟩, |10⟩, |11⟩
}

impl TwoQubitState {
    /// Create |00⟩
    fn zero() -> Self {
        Self { amp: [C::one(), C::zero(), C::zero(), C::zero()] }
    }
    
    /// Create the SINGLET state: (|01⟩ - |10⟩)/√2
    fn singlet() -> Self {
        let s = 1.0 / SQRT_2;
        Self {
            amp: [
                C::zero(),           // |00⟩
                C::new(s, 0.0),      // |01⟩
                C::new(-s, 0.0),     // |10⟩
                C::zero(),           // |11⟩
            ]
        }
    }
    
    /// Create the TRIPLET state: (|01⟩ + |10⟩)/√2
    fn triplet() -> Self {
        let s = 1.0 / SQRT_2;
        Self {
            amp: [
                C::zero(),
                C::new(s, 0.0),
                C::new(s, 0.0),
                C::zero(),
            ]
        }
    }
    
    /// Create Bell state |Φ+⟩ = (|00⟩ + |11⟩)/√2
    fn phi_plus() -> Self {
        let s = 1.0 / SQRT_2;
        Self {
            amp: [
                C::new(s, 0.0),
                C::zero(),
                C::zero(),
                C::new(s, 0.0),
            ]
        }
    }
    
    /// Normalize the state
    fn normalize(&mut self) {
        let norm: f64 = self.amp.iter().map(|a| a.norm_sq()).sum::<f64>().sqrt();
        if norm > 1e-10 {
            for a in &mut self.amp {
                *a = a.scale(1.0 / norm);
            }
        }
    }
    
    /// Inner product ⟨ψ|φ⟩
    fn inner(&self, other: &Self) -> C {
        let mut sum = C::zero();
        for i in 0..4 {
            sum = sum.add(&self.amp[i].conj().mul(&other.amp[i]));
        }
        sum
    }
    
    /// Apply single-qubit rotation to qubit q (0 or 1)
    /// R(θ) around axis n = (sin(φ), 0, cos(φ)) in Bloch sphere
    fn rotate(&self, qubit: usize, theta: f64, phi: f64) -> Self {
        let c = (theta / 2.0).cos();
        let s = (theta / 2.0).sin();
        
        // Rotation matrix elements
        let r00 = C::new(c, 0.0);
        let r01 = C::new(-s * phi.sin(), -s * phi.cos());
        let r10 = C::new(s * phi.sin(), -s * phi.cos());
        let r11 = C::new(c, 0.0);
        
        let mut new_amp = [C::zero(); 4];
        
        if qubit == 0 {
            // Rotate first qubit
            // |00⟩ -> r00|00⟩ + r10|10⟩
            // |01⟩ -> r00|01⟩ + r10|11⟩
            // |10⟩ -> r01|00⟩ + r11|10⟩
            // |11⟩ -> r01|01⟩ + r11|11⟩
            new_amp[0] = r00.mul(&self.amp[0]).add(&r01.mul(&self.amp[2]));
            new_amp[1] = r00.mul(&self.amp[1]).add(&r01.mul(&self.amp[3]));
            new_amp[2] = r10.mul(&self.amp[0]).add(&r11.mul(&self.amp[2]));
            new_amp[3] = r10.mul(&self.amp[1]).add(&r11.mul(&self.amp[3]));
        } else {
            // Rotate second qubit
            new_amp[0] = r00.mul(&self.amp[0]).add(&r01.mul(&self.amp[1]));
            new_amp[1] = r10.mul(&self.amp[0]).add(&r11.mul(&self.amp[1]));
            new_amp[2] = r00.mul(&self.amp[2]).add(&r01.mul(&self.amp[3]));
            new_amp[3] = r10.mul(&self.amp[2]).add(&r11.mul(&self.amp[3]));
        }
        
        Self { amp: new_amp }
    }
    
    /// Measure in computational basis, return probabilities
    fn probabilities(&self) -> [f64; 4] {
        [
            self.amp[0].norm_sq(),
            self.amp[1].norm_sq(),
            self.amp[2].norm_sq(),
            self.amp[3].norm_sq(),
        ]
    }
    
    /// Expectation value of σ_z ⊗ σ_z
    fn expect_zz(&self) -> f64 {
        let p = self.probabilities();
        // |00⟩: +1, |01⟩: -1, |10⟩: -1, |11⟩: +1
        p[0] - p[1] - p[2] + p[3]
    }
    
    /// Measure correlation E(a,b) where a,b are measurement angles
    /// This rotates each qubit then measures ZZ
    fn correlation(&self, angle_a: f64, angle_b: f64) -> f64 {
        // Rotate qubit 0 by angle_a around Y axis (measure in rotated basis)
        // Rotate qubit 1 by angle_b around Y axis
        let rotated = self.rotate(0, angle_a, PI/2.0).rotate(1, angle_b, PI/2.0);
        rotated.expect_zz()
    }
}

/// Compute CHSH parameter S for a given state
fn compute_chsh(state: &TwoQubitState) -> f64 {
    // Optimal angles for maximum violation
    let a = 0.0;
    let a_prime = PI / 2.0;
    let b = PI / 4.0;
    let b_prime = 3.0 * PI / 4.0;
    
    let e_ab = state.correlation(a, b);
    let e_ab_prime = state.correlation(a, b_prime);
    let e_a_prime_b = state.correlation(a_prime, b);
    let e_a_prime_b_prime = state.correlation(a_prime, b_prime);
    
    (e_ab - e_ab_prime + e_a_prime_b + e_a_prime_b_prime).abs()
}

/// Test with noise/decoherence
fn compute_chsh_with_noise(state: &TwoQubitState, noise: f64) -> f64 {
    if noise < 0.001 {
        return compute_chsh(state);
    }
    
    let mut rng = rand::thread_rng();
    let trials = 1000;
    let mut sum = 0.0;
    
    for _ in 0..trials {
        // Add small random perturbation to angles
        let a = rng.gen_range(-noise..noise);
        let a_prime = PI / 2.0 + rng.gen_range(-noise..noise);
        let b = PI / 4.0 + rng.gen_range(-noise..noise);
        let b_prime = 3.0 * PI / 4.0 + rng.gen_range(-noise..noise);
        
        let e_ab = state.correlation(a, b);
        let e_ab_prime = state.correlation(a, b_prime);
        let e_a_prime_b = state.correlation(a_prime, b);
        let e_a_prime_b_prime = state.correlation(a_prime, b_prime);
        
        sum += (e_ab - e_ab_prime + e_a_prime_b + e_a_prime_b_prime).abs();
    }
    
    sum / trials as f64
}

/// Create a "classical" correlated state (product state with shared randomness)
fn classical_correlated_state() -> TwoQubitState {
    let mut rng = rand::thread_rng();
    // Random product state - cannot violate Bell
    let theta1 = rng.gen_range(0.0..PI);
    let theta2 = rng.gen_range(0.0..PI);
    
    let c1 = (theta1 / 2.0).cos();
    let s1 = (theta1 / 2.0).sin();
    let c2 = (theta2 / 2.0).cos();
    let s2 = (theta2 / 2.0).sin();
    
    TwoQubitState {
        amp: [
            C::new(c1 * c2, 0.0),  // |00⟩
            C::new(c1 * s2, 0.0),  // |01⟩
            C::new(s1 * c2, 0.0),  // |10⟩
            C::new(s1 * s2, 0.0),  // |11⟩
        ]
    }
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     EXPERIMENT 14: Singlet States + Bell Test                    ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("  The DEFINITIVE test for quantum correlations.\n");
    println!("  Classical bound:   S ≤ 2.000");
    println!("  Tsirelson bound:   S ≤ 2.828 (2√2)");
    println!("  Quantum maximum:   S = 2.828 (for singlet state)\n");

    println!("═══════════════════════════════════════════════════════════════════");
    println!("TEST 1: SINGLET STATE (|01⟩ - |10⟩)/√2");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let singlet = TwoQubitState::singlet();
    let s_singlet = compute_chsh(&singlet);
    
    println!("  State: |ψ⟩ = (|01⟩ - |10⟩)/√2");
    println!("  CHSH S = {:.4}", s_singlet);
    println!();
    
    if s_singlet > 2.0 {
        println!("  ★★★ BELL VIOLATION! S > 2 ★★★");
    } else {
        println!("  ○ No violation (S ≤ 2)");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 2: OTHER BELL STATES");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let triplet = TwoQubitState::triplet();
    let phi_plus = TwoQubitState::phi_plus();
    
    let s_triplet = compute_chsh(&triplet);
    let s_phi_plus = compute_chsh(&phi_plus);
    
    println!("  Triplet (|01⟩ + |10⟩)/√2:  S = {:.4}", s_triplet);
    println!("  Φ+ (|00⟩ + |11⟩)/√2:       S = {:.4}", s_phi_plus);

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 3: CLASSICAL PRODUCT STATES");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  Testing 100 random product states (should all have S ≤ 2)...\n");
    
    let mut max_classical = 0.0;
    let mut violations = 0;
    
    for _ in 0..100 {
        let classical = classical_correlated_state();
        let s = compute_chsh(&classical);
        if s > max_classical { max_classical = s; }
        if s > 2.0 { violations += 1; }
    }
    
    println!("  Maximum S from product states: {:.4}", max_classical);
    println!("  Violations (S > 2): {}/100", violations);
    
    if violations == 0 {
        println!("\n  ✓ Product states correctly bounded by S ≤ 2");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("TEST 4: EFFECT OF NOISE");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  How does noise affect Bell violation?\n");
    
    let noise_levels = [0.0, 0.01, 0.05, 0.1, 0.2, 0.5];
    
    for &noise in &noise_levels {
        let s = compute_chsh_with_noise(&singlet, noise);
        let status = if s > 2.0 { "✓" } else { "○" };
        println!("  Noise = {:.2}: S = {:.4} {}", noise, s, status);
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("SUMMARY");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  ┌─────────────────────────┬──────────┬─────────────┐");
    println!("  │ State                   │ S value  │ Violates?   │");
    println!("  ├─────────────────────────┼──────────┼─────────────┤");
    println!("  │ Singlet                 │ {:.4}   │ {}           │", 
        s_singlet, if s_singlet > 2.0 { "YES ★" } else { "NO" });
    println!("  │ Triplet                 │ {:.4}   │ {}           │", 
        s_triplet, if s_triplet > 2.0 { "YES ★" } else { "NO" });
    println!("  │ Φ+                      │ {:.4}   │ {}           │", 
        s_phi_plus, if s_phi_plus > 2.0 { "YES ★" } else { "NO" });
    println!("  │ Classical (max)         │ {:.4}   │ {}           │", 
        max_classical, if max_classical > 2.0 { "YES" } else { "NO" });
    println!("  └─────────────────────────┴──────────┴─────────────┘");

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INTERPRETATION FOR QSPACE");
    println!("═══════════════════════════════════════════════════════════════════\n");

    if s_singlet > 2.0 {
        println!("  This experiment demonstrates that PROPER quantum states");
        println!("  (singlet, Bell states) DO violate Bell inequality.");
        println!();
        println!("  The question for QSpace-Emergence is:");
        println!("  Can the critical dynamics PRODUCE such states spontaneously?");
        println!();
        println!("  Experiments 12-13 showed: NO (so far)");
        println!();
        println!("  The missing ingredient is not just:");
        println!("    - Complex phases");
        println!("    - Global modes");
        println!("    - Non-factorizability");
        println!();
        println!("  It is the SPECIFIC STRUCTURE of entangled states:");
        println!("    |ψ⟩ = (|01⟩ - |10⟩)/√2");
        println!();
        println!("  This structure has:");
        println!("    - Perfect anti-correlation in Z basis");
        println!("    - Perfect anti-correlation in X basis");
        println!("    - Perfect anti-correlation in ANY basis");
        println!();
        println!("  That is what makes it violate Bell.");
    }

    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("CONCLUSION");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("  QSpace-Core CAN simulate Bell violation (this experiment).");
    println!();
    println!("  QSpace-Emergence CANNOT produce Bell violation from");
    println!("  critical dynamics alone (Experiments 12-13).");
    println!();
    println!("  This is a fundamental result:");
    println!();
    println!("    CRITICAL AMPLIFICATION OF DIFFERENCES");
    println!("    ≠");
    println!("    QUANTUM ENTANGLEMENT");
    println!();
    println!("  They are related but not identical phenomena.");
    println!();
}
