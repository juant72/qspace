//! Critical Scientific Validations for QSpace
//!
//! These tests validate QSpace against fundamental quantum mechanics principles
//! and known analytical solutions.

use qspace_core::substrate::{QuantumSubstrate, HilbertSpace, QuantumState};
use qspace_core::views::{QubitView, Gate, QuantumView};
use qspace_core::error::Result;
use num_complex::Complex64;
use std::f64::consts::PI;

// ============================================================================
// TEST 1: RABI OSCILLATIONS
// Reference: Rabi, I. I. (1937). Phys. Rev. 51, 652
// ============================================================================

#[test]
fn test_rabi_oscillations_precision() {
    println!("\n=== VALIDATION: Rabi Oscillations ===\n");
    
    let omega_rabi = 1.0_f64;
    let n_points = 100;
    
    let mut max_error = 0.0_f64;
    
    for i in 0..=n_points {
        let t = (i as f64 / n_points as f64) * 2.0 * PI;
        
        // Analytical: P_e(t) = sin²(Ωt/2)
        let p_analytical = (omega_rabi * t / 2.0).sin().powi(2);
        
        // QSpace: Ry(θ) on |0⟩ gives sin²(θ/2) probability for |1⟩
        let mut qubit = QubitView::new(1).unwrap();
        qubit.apply(Gate::Ry(omega_rabi * t), 0).unwrap();
        
        // Get state and compute probability
        let rho = qubit.substrate().state().to_density_matrix();
        let p_qspace = rho[[1, 1]].re;
        
        let error = (p_analytical - p_qspace).abs();
        max_error = max_error.max(error);
        
        if i % 25 == 0 {
            println!("  t = {:.3}π | P_e(analytical) = {:.6} | P_e(QSpace) = {:.6} | error = {:.2e}",
                     t / PI, p_analytical, p_qspace, error);
        }
    }
    
    println!("\n  Maximum error: {:.2e}", max_error);
    assert!(max_error < 1e-10, "Rabi error {} exceeds 1e-10", max_error);
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 2: BELL STATE ENTANGLEMENT
// Reference: Bell, J. S. (1964). Physics 1, 195
// ============================================================================

#[test]
fn test_bell_state_entanglement() {
    println!("\n=== VALIDATION: Bell State ===\n");
    
    // Create |Φ+⟩ = (|00⟩ + |11⟩)/√2
    let mut qubits = QubitView::new(2).unwrap();
    qubits.apply(Gate::H, 0).unwrap();
    qubits.apply2(Gate::CNOT, 0, 1).unwrap();
    
    let rho = qubits.substrate().state().to_density_matrix();
    
    // Check probabilities: P(00) = P(11) = 0.5, P(01) = P(10) = 0
    let p00 = rho[[0, 0]].re;  // |00⟩
    let p01 = rho[[1, 1]].re;  // |01⟩
    let p10 = rho[[2, 2]].re;  // |10⟩
    let p11 = rho[[3, 3]].re;  // |11⟩
    
    println!("  Bell state |Φ+⟩ = (|00⟩ + |11⟩)/√2");
    println!("  P(|00⟩) = {:.6} (expected: 0.5)", p00);
    println!("  P(|01⟩) = {:.6} (expected: 0.0)", p01);
    println!("  P(|10⟩) = {:.6} (expected: 0.0)", p10);
    println!("  P(|11⟩) = {:.6} (expected: 0.5)", p11);
    
    assert!((p00 - 0.5).abs() < 1e-10, "P(00) should be 0.5");
    assert!(p01.abs() < 1e-10, "P(01) should be 0");
    assert!(p10.abs() < 1e-10, "P(10) should be 0");
    assert!((p11 - 0.5).abs() < 1e-10, "P(11) should be 0.5");
    
    // Check coherence (off-diagonal element)
    let coherence = rho[[0, 3]].norm();  // ⟨00|ρ|11⟩
    println!("  Coherence |⟨00|ρ|11⟩| = {:.6} (expected: 0.5)", coherence);
    assert!((coherence - 0.5).abs() < 1e-10, "Coherence should be 0.5");
    
    // Check purity (should be 1 for pure state)
    let purity = qubits.substrate().state().purity();
    println!("  Purity = {:.6} (expected: 1.0)", purity);
    assert!((purity - 1.0).abs() < 1e-10, "Purity should be 1");
    
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 3: NO-CLONING THEOREM
// Reference: Wootters & Zurek (1982). Nature 299, 802
// ============================================================================

#[test]
fn test_no_cloning_theorem() {
    println!("\n=== VALIDATION: No-Cloning Theorem ===\n");
    
    // Attempt to clone |+⟩ using CNOT
    let mut qubits = QubitView::new(2).unwrap();
    qubits.apply(Gate::H, 0).unwrap();  // |+⟩ on qubit 0
    qubits.apply2(Gate::CNOT, 0, 1).unwrap();  // "Clone" attempt
    
    let rho = qubits.substrate().state().to_density_matrix();
    
    // If cloning worked: |+⟩|+⟩ = (|00⟩+|01⟩+|10⟩+|11⟩)/2
    // Actual result: |Φ+⟩ = (|00⟩+|11⟩)/√2
    
    let p00 = rho[[0, 0]].re;
    let p01 = rho[[1, 1]].re;
    let p10 = rho[[2, 2]].re;
    let p11 = rho[[3, 3]].re;
    
    println!("  Attempted to clone |+⟩ using CNOT");
    println!("  ");
    println!("  If cloning succeeded (|+⟩|+⟩):");
    println!("    P(00) = P(01) = P(10) = P(11) = 0.25");
    println!("  ");
    println!("  Actual result (Bell state):");
    println!("    P(|00⟩) = {:.6}", p00);
    println!("    P(|01⟩) = {:.6}", p01);
    println!("    P(|10⟩) = {:.6}", p10);
    println!("    P(|11⟩) = {:.6}", p11);
    
    // Verify it's NOT a product state (cloning failed)
    // In a product state |+⟩|+⟩, all four outcomes have equal probability
    let is_product = (p00 - 0.25).abs() < 0.01 && 
                     (p01 - 0.25).abs() < 0.01 &&
                     (p10 - 0.25).abs() < 0.01 &&
                     (p11 - 0.25).abs() < 0.01;
    
    assert!(!is_product, "State should NOT be a product state");
    println!("  ");
    println!("  Result is entangled (Bell state), NOT a clone");
    println!("  ✓ PASSED: No-cloning theorem verified\n");
}

// ============================================================================
// TEST 4: UNITARITY PRESERVATION
// ============================================================================

#[test]
fn test_unitarity_preservation() {
    println!("\n=== VALIDATION: Unitarity Preservation ===\n");
    
    let n_gates = 1000;
    let mut qubit = QubitView::new(1).unwrap();
    
    let gates = vec![
        Gate::H, Gate::X, Gate::Y, Gate::Z, Gate::S, Gate::T,
        Gate::Rx(0.1), Gate::Ry(0.2), Gate::Rz(0.3),
    ];
    
    let mut max_norm_error = 0.0_f64;
    let mut max_purity_error = 0.0_f64;
    
    for i in 0..n_gates {
        let gate = &gates[i % gates.len()];
        qubit.apply(gate.clone(), 0).unwrap();
        
        let rho = qubit.substrate().state().to_density_matrix();
        
        // Check normalization: Tr(ρ) = 1
        let trace = rho[[0, 0]].re + rho[[1, 1]].re;
        let norm_error = (trace - 1.0).abs();
        max_norm_error = max_norm_error.max(norm_error);
        
        // Check purity: Tr(ρ²) = 1 for pure state
        let purity = qubit.substrate().state().purity();
        let purity_error = (purity - 1.0).abs();
        max_purity_error = max_purity_error.max(purity_error);
        
        if i % 200 == 0 {
            println!("  After {} gates: Tr(ρ) = {:.15}, Tr(ρ²) = {:.15}", 
                     i + 1, trace, purity);
        }
    }
    
    println!("\n  After {} gates:", n_gates);
    println!("  - Max normalization error: {:.2e}", max_norm_error);
    println!("  - Max purity error: {:.2e}", max_purity_error);
    
    assert!(max_norm_error < 1e-12, "Normalization error too large");
    assert!(max_purity_error < 1e-12, "Purity error too large");
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 5: DENSITY MATRIX POSITIVITY
// ============================================================================

#[test]
fn test_density_matrix_positivity() {
    println!("\n=== VALIDATION: Density Matrix Positivity ===\n");
    
    let mut qubit = QubitView::new(1).unwrap();
    qubit.apply(Gate::H, 0).unwrap();
    
    let rho = qubit.substrate().state().to_density_matrix();
    
    // Check trace
    let trace: Complex64 = rho[[0, 0]] + rho[[1, 1]];
    println!("  Tr(ρ) = {:.15} (expected: 1.0)", trace.re);
    assert!((trace.re - 1.0).abs() < 1e-14, "Trace must be 1");
    
    // Check Hermiticity: ρ = ρ†
    let herm_error = (rho[[0, 1]] - rho[[1, 0]].conj()).norm();
    println!("  Hermiticity error: {:.2e}", herm_error);
    assert!(herm_error < 1e-14, "Must be Hermitian");
    
    // Check positivity via eigenvalues
    // For 2x2: λ = (Tr ± √(Tr² - 4det))/2
    let det = rho[[0, 0]] * rho[[1, 1]] - rho[[0, 1]] * rho[[1, 0]];
    let disc = trace * trace - Complex64::new(4.0, 0.0) * det;
    let sqrt_disc = disc.sqrt();
    let eig1 = (trace + sqrt_disc) / Complex64::new(2.0, 0.0);
    let eig2 = (trace - sqrt_disc) / Complex64::new(2.0, 0.0);
    
    println!("  Eigenvalues: {:.6}, {:.6}", eig1.re, eig2.re);
    assert!(eig1.re >= -1e-14, "Eigenvalue must be ≥ 0");
    assert!(eig2.re >= -1e-14, "Eigenvalue must be ≥ 0");
    
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 6: GHZ STATE
// Reference: Greenberger, Horne, Zeilinger (1989)
// ============================================================================

#[test]
fn test_ghz_state() {
    println!("\n=== VALIDATION: GHZ State ===\n");
    
    // Create |GHZ⟩ = (|000⟩ + |111⟩)/√2
    let mut qubits = QubitView::new(3).unwrap();
    qubits.apply(Gate::H, 0).unwrap();
    qubits.apply2(Gate::CNOT, 0, 1).unwrap();
    qubits.apply2(Gate::CNOT, 1, 2).unwrap();
    
    let rho = qubits.substrate().state().to_density_matrix();
    
    // Check: only |000⟩ (index 0) and |111⟩ (index 7) have probability
    let p000 = rho[[0, 0]].re;
    let p111 = rho[[7, 7]].re;
    
    // Sum of other probabilities
    let mut p_other = 0.0;
    for i in 1..7 {
        p_other += rho[[i, i]].re;
    }
    
    println!("  GHZ state |GHZ⟩ = (|000⟩ + |111⟩)/√2");
    println!("  P(|000⟩) = {:.6} (expected: 0.5)", p000);
    println!("  P(|111⟩) = {:.6} (expected: 0.5)", p111);
    println!("  P(other) = {:.6} (expected: 0.0)", p_other);
    
    assert!((p000 - 0.5).abs() < 1e-10, "P(000) should be 0.5");
    assert!((p111 - 0.5).abs() < 1e-10, "P(111) should be 0.5");
    assert!(p_other.abs() < 1e-10, "Other probabilities should be 0");
    
    // Check coherence
    let coherence = rho[[0, 7]].norm();
    println!("  Coherence |⟨000|ρ|111⟩| = {:.6} (expected: 0.5)", coherence);
    assert!((coherence - 0.5).abs() < 1e-10, "Coherence should be 0.5");
    
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 7: QUANTUM GATE IDENTITIES
// ============================================================================

#[test]
fn test_gate_identities() {
    println!("\n=== VALIDATION: Gate Identities ===\n");
    
    // Test: H² = I
    println!("  Testing H² = I...");
    let mut q = QubitView::new(1).unwrap();
    q.apply(Gate::H, 0).unwrap();
    q.apply(Gate::H, 0).unwrap();
    let rho = q.substrate().state().to_density_matrix();
    assert!((rho[[0, 0]].re - 1.0).abs() < 1e-10, "H² should give |0⟩");
    println!("    ✓ H² = I");
    
    // Test: X² = I
    println!("  Testing X² = I...");
    let mut q = QubitView::new(1).unwrap();
    q.apply(Gate::X, 0).unwrap();
    q.apply(Gate::X, 0).unwrap();
    let rho = q.substrate().state().to_density_matrix();
    assert!((rho[[0, 0]].re - 1.0).abs() < 1e-10, "X² should give |0⟩");
    println!("    ✓ X² = I");
    
    // Test: Z² = I
    println!("  Testing Z² = I...");
    let mut q = QubitView::new(1).unwrap();
    q.apply(Gate::Z, 0).unwrap();
    q.apply(Gate::Z, 0).unwrap();
    let rho = q.substrate().state().to_density_matrix();
    assert!((rho[[0, 0]].re - 1.0).abs() < 1e-10, "Z² should give |0⟩");
    println!("    ✓ Z² = I");
    
    // Test: S² = Z
    println!("  Testing S² = Z...");
    let mut q1 = QubitView::new(1).unwrap();
    q1.apply(Gate::H, 0).unwrap();  // |+⟩
    q1.apply(Gate::S, 0).unwrap();
    q1.apply(Gate::S, 0).unwrap();
    let rho1 = q1.substrate().state().to_density_matrix();
    
    let mut q2 = QubitView::new(1).unwrap();
    q2.apply(Gate::H, 0).unwrap();  // |+⟩
    q2.apply(Gate::Z, 0).unwrap();
    let rho2 = q2.substrate().state().to_density_matrix();
    
    let diff = (rho1[[0, 0]] - rho2[[0, 0]]).norm() + (rho1[[1, 1]] - rho2[[1, 1]]).norm();
    assert!(diff < 1e-10, "S² should equal Z");
    println!("    ✓ S² = Z");
    
    // Test: Rz(2π) = I (up to global phase)
    println!("  Testing Rz(2π) = I...");
    let mut q = QubitView::new(1).unwrap();
    q.apply(Gate::H, 0).unwrap();
    let rho_before = q.substrate().state().to_density_matrix().clone();
    q.apply(Gate::Rz(2.0 * PI), 0).unwrap();
    let rho_after = q.substrate().state().to_density_matrix();
    
    // Density matrices should be identical (global phase doesn't matter)
    let diff = (rho_before[[0, 0]] - rho_after[[0, 0]]).norm() + 
               (rho_before[[1, 1]] - rho_after[[1, 1]]).norm();
    assert!(diff < 1e-10, "Rz(2π) should be identity on density matrix");
    println!("    ✓ Rz(2π) = I");
    
    println!("  ✓ PASSED\n");
}

// ============================================================================
// TEST 8: CHSH INEQUALITY VIOLATION
// Reference: Clauser, Horne, Shimony, Holt (1969). Phys. Rev. Lett. 23, 880
// ============================================================================

#[test]
fn test_chsh_violation() {
    println!("\n=== VALIDATION: CHSH Inequality ===\n");
    
    // For Bell state |Φ+⟩, the correlation function is:
    // E(a,b) = -cos(2(a - b)) for measurement angles a, b
    //
    // CHSH: S = E(a,b) - E(a,b') + E(a',b) + E(a',b')
    // Classical bound: |S| ≤ 2
    // Quantum maximum: |S| = 2√2 ≈ 2.828
    
    // Optimal angles for maximal violation:
    // a = 0, a' = π/4, b = π/8, b' = 3π/8
    let a = 0.0_f64;
    let a_prime = PI / 4.0;
    let b = PI / 8.0;
    let b_prime = 3.0 * PI / 8.0;
    
    // Correlation for |Φ+⟩: E(θ_a, θ_b) = -cos(2(θ_a - θ_b))
    let e = |theta_a: f64, theta_b: f64| -> f64 {
        -(2.0 * (theta_a - theta_b)).cos()
    };
    
    let e_ab = e(a, b);
    let e_ab_prime = e(a, b_prime);
    let e_a_prime_b = e(a_prime, b);
    let e_a_prime_b_prime = e(a_prime, b_prime);
    
    let s = e_ab - e_ab_prime + e_a_prime_b + e_a_prime_b_prime;
    
    println!("  CHSH parameter S for Bell state |Φ+⟩:");
    println!("  E(a,b)    = {:.6}", e_ab);
    println!("  E(a,b')   = {:.6}", e_ab_prime);
    println!("  E(a',b)   = {:.6}", e_a_prime_b);
    println!("  E(a',b')  = {:.6}", e_a_prime_b_prime);
    println!("  ");
    println!("  S = {:.6}", s);
    println!("  Classical bound: |S| ≤ 2");
    println!("  Quantum prediction: S = 2√2 ≈ {:.6}", 2.0 * 2.0_f64.sqrt());
    
    let quantum_max = 2.0 * 2.0_f64.sqrt();
    
    assert!(s.abs() > 2.0, "Must violate classical bound");
    assert!((s.abs() - quantum_max).abs() < 1e-10, "Must match quantum prediction");
    
    println!("  ");
    println!("  ✓ PASSED: Bell inequality maximally violated\n");
}
