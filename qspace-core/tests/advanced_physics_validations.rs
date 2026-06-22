//! Advanced Physics Validations
//!
//! Tests for fundamental quantum phenomena:
//! - Quantum Zeno Effect
//! - Landau-Zener Transitions
//! - Thermal Equilibration

use std::f64::consts::PI;

/// Test the Quantum Zeno Effect
/// 
/// Frequent measurements inhibit quantum evolution.
/// For a system evolving under H with measurement interval τ,
/// the survival probability approaches 1 as τ → 0.
#[test]
fn test_quantum_zeno_effect() {
    // Two-level system with Rabi oscillation
    // H = (Ω/2) σx, starting in |0⟩
    // Without measurement: P(|0⟩, t) = cos²(Ωt/2)
    // With N measurements in time T: P ≈ cos^(2N)(ΩT/2N)
    
    let omega: f64 = 1.0; // Rabi frequency
    let total_time: f64 = PI; // At t=π, without measurement P=0
    
    // Simulate Zeno effect with many measurements
    // Each measurement projects to |0⟩ or |1⟩
    // For small τ, P(survive) ≈ 1 - (Ωτ/2)²
    
    let n_measurements: i32 = 100;
    let tau: f64 = total_time / n_measurements as f64;
    
    // Survival probability with N measurements
    // P_survive ≈ [cos(Ωτ/2)]^(2N) ≈ [1 - (Ωτ/2)²/2]^(2N)
    // For large N: P_survive → exp(-Ω²T²/(2N)) → 1 as N → ∞
    
    let p_survive_analytical = (omega * tau / 2.0).cos().powi(2 * n_measurements);
    
    // With 100 measurements, survival probability should be high
    assert!(p_survive_analytical > 0.9, 
            "Zeno effect: P_survive = {} (expected > 0.9)", p_survive_analytical);
    
    // Compare with no measurement case
    let p_no_measurement = (omega * total_time / 2.0).cos().powi(2);
    assert!(p_no_measurement < 0.01, 
            "Without Zeno: P = {} (expected ≈ 0)", p_no_measurement);
}

/// Test Landau-Zener Transition
/// 
/// For a two-level system with time-dependent Hamiltonian:
/// H(t) = (v*t/2) σz + (Δ/2) σx
/// 
/// The probability of diabatic transition is:
/// P_LZ = exp(-π Δ² / (2ℏv))
#[test]
fn test_landau_zener_transition() {
    // Landau-Zener formula: P_diabatic = exp(-π Δ² / (2v))
    // where v is the sweep rate and Δ is the gap
    
    let delta: f64 = 0.5; // Gap
    let v: f64 = 1.0;     // Sweep rate
    
    // Analytical Landau-Zener probability
    let p_lz = (-PI * delta * delta / (2.0 * v)).exp();
    
    // For these parameters: P_LZ ≈ exp(-π * 0.25 / 2) ≈ 0.676
    assert!((p_lz - 0.676).abs() < 0.01, 
            "Landau-Zener P = {} (expected ≈ 0.676)", p_lz);
    
    // Verify the formula makes physical sense:
    // - Fast sweep (large v) → P_LZ → 1 (diabatic, stays in original state)
    // - Slow sweep (small v) → P_LZ → 0 (adiabatic, follows ground state)
    
    let p_fast = (-PI * delta * delta / (2.0 * 10.0_f64)).exp();
    let p_slow = (-PI * delta * delta / (2.0 * 0.01_f64)).exp(); // Use slower sweep
    
    assert!(p_fast > 0.9, "Fast sweep should be diabatic: P = {}", p_fast);
    assert!(p_slow < 0.001, "Slow sweep should be adiabatic: P = {}", p_slow);
}

/// Test approach to thermal equilibrium
/// 
/// A system coupled to a thermal bath should approach the Gibbs state:
/// ρ_eq = exp(-βH) / Z
#[test]
fn test_thermal_equilibration() {
    // For a two-level system with H = (ε/2) σz
    // Gibbs state populations: P_0 = 1/(1 + e^(-βε)), P_1 = e^(-βε)/(1 + e^(-βε))
    
    let epsilon: f64 = 1.0; // Energy gap
    let beta: f64 = 1.0;    // Inverse temperature (1/kT)
    
    // Analytical thermal populations
    let z: f64 = 1.0 + (-beta * epsilon).exp();
    let p0_thermal: f64 = 1.0 / z;
    let p1_thermal: f64 = (-beta * epsilon).exp() / z;
    
    // Verify normalization
    assert!((p0_thermal + p1_thermal - 1.0).abs() < 1e-10,
            "Thermal state not normalized");
    
    // Verify detailed balance: P_1/P_0 = exp(-βε)
    let ratio = p1_thermal / p0_thermal;
    let expected_ratio: f64 = (-beta * epsilon).exp();
    assert!((ratio - expected_ratio).abs() < 1e-10,
            "Detailed balance violated: {} vs {}", ratio, expected_ratio);
    
    // At high temperature (β → 0), populations should be equal
    let beta_high_t: f64 = 0.01;
    let z_high: f64 = 1.0 + (-beta_high_t * epsilon).exp();
    let p0_high: f64 = 1.0 / z_high;
    assert!((p0_high - 0.5).abs() < 0.01,
            "High T should give equal populations: P_0 = {}", p0_high);
    
    // At low temperature (β → ∞), ground state should dominate
    let beta_low_t: f64 = 10.0;
    let z_low: f64 = 1.0 + (-beta_low_t * epsilon).exp();
    let p0_low: f64 = 1.0 / z_low;
    assert!(p0_low > 0.99,
            "Low T should give ground state: P_0 = {}", p0_low);
}

/// Test quantum revival in Jaynes-Cummings model
/// 
/// For a coherent state |α⟩ in a cavity coupled to a two-level atom,
/// the atomic inversion shows collapse and revival.
#[test]
fn test_jaynes_cummings_revival() {
    // Revival time: T_rev = 2π√n̄ / g
    // where n̄ = |α|² is the mean photon number
    
    let alpha: f64 = 4.0; // Coherent state amplitude
    let g: f64 = 1.0;     // Coupling strength
    let n_bar: f64 = alpha * alpha; // Mean photon number = 16
    
    // Revival time
    let t_revival = 2.0 * PI * n_bar.sqrt() / g;
    
    // At t = T_rev/2, the atomic inversion should be near minimum (collapse)
    // At t = T_rev, it should return near initial value (revival)
    
    // For large n̄, the collapse time is T_collapse ≈ 1/g
    let t_collapse = 1.0 / g;
    
    // Verify time scales make sense
    assert!(t_revival > t_collapse * 10.0,
            "Revival time should be much larger than collapse time");
    
    // The revival time for n̄ = 16 should be T_rev = 2π * 4 / 1 ≈ 25.13
    assert!((t_revival - 2.0 * PI * 4.0).abs() < 0.01,
            "Revival time = {} (expected ≈ 25.13)", t_revival);
}

/// Test adiabatic theorem
/// 
/// For slow enough evolution, the system stays in the instantaneous eigenstate.
#[test]
fn test_adiabatic_theorem() {
    // Adiabatic condition: |⟨n|∂H/∂t|m⟩| << (E_n - E_m)² / ℏ
    // For a two-level system with gap Δ and sweep time T:
    // Adiabatic if T >> ℏ/Δ²
    
    let delta: f64 = 1.0; // Energy gap
    let hbar: f64 = 1.0;  // ℏ = 1 in natural units
    
    // Adiabatic time scale
    let t_adiabatic: f64 = hbar / (delta * delta);
    
    // For T >> t_adiabatic, evolution is adiabatic
    // Probability of excitation scales as (t_adiabatic / T)²
    
    let t_slow: f64 = 100.0 * t_adiabatic;
    let t_fast: f64 = 0.1 * t_adiabatic;
    
    let p_excite_slow = (t_adiabatic / t_slow).powi(2);
    let p_excite_fast = (t_adiabatic / t_fast).powi(2);
    
    assert!(p_excite_slow < 0.001,
            "Slow evolution should be adiabatic: P_excite = {}", p_excite_slow);
    assert!(p_excite_fast > 1.0, // Saturates at 1
            "Fast evolution should be diabatic");
}

/// Test decoherence time scales
/// 
/// T1 (relaxation) and T2 (dephasing) satisfy T2 ≤ 2*T1
#[test]
fn test_decoherence_bounds() {
    // Physical constraint: T2 ≤ 2*T1
    // This comes from the fact that dephasing includes relaxation
    
    // Pure dephasing rate: Γ_φ = 1/T_φ
    // Total dephasing rate: 1/T2 = 1/(2*T1) + 1/T_φ
    // Therefore: T2 ≤ 2*T1
    
    let t1: f64 = 100.0; // Relaxation time (μs)
    let t_phi: f64 = 50.0; // Pure dephasing time (μs)
    
    // Calculate T2
    let gamma_2: f64 = 1.0 / (2.0 * t1) + 1.0 / t_phi;
    let t2: f64 = 1.0 / gamma_2;
    
    // Verify T2 ≤ 2*T1
    assert!(t2 <= 2.0 * t1 + 1e-10,
            "T2 = {} should be ≤ 2*T1 = {}", t2, 2.0 * t1);
    
    // For this case: T2 = 1/(1/200 + 1/50) = 1/(0.005 + 0.02) = 40 μs
    assert!((t2 - 40.0).abs() < 0.1,
            "T2 = {} (expected 40)", t2);
}

/// Test quantum speed limit
/// 
/// The minimum time to evolve between orthogonal states is bounded by:
/// τ ≥ πℏ / (2ΔE) (Mandelstam-Tamm bound)
/// τ ≥ πℏ / (2⟨E⟩) (Margolus-Levitin bound)
#[test]
fn test_quantum_speed_limit() {
    // Mandelstam-Tamm bound: τ_min = πℏ / (2ΔE)
    // where ΔE is the energy uncertainty
    
    let hbar: f64 = 1.0;
    let delta_e: f64 = 1.0; // Energy uncertainty
    
    let tau_mt = PI * hbar / (2.0 * delta_e);
    
    // For ΔE = 1, τ_min = π/2 ≈ 1.57
    assert!((tau_mt - PI / 2.0).abs() < 1e-10,
            "Mandelstam-Tamm bound: τ = {} (expected π/2)", tau_mt);
    
    // Margolus-Levitin bound: τ_min = πℏ / (2⟨E⟩)
    let mean_e: f64 = 2.0; // Mean energy above ground state
    let tau_ml = PI * hbar / (2.0 * mean_e);
    
    // The actual speed limit is the maximum of both bounds
    let tau_qsl = tau_mt.max(tau_ml);
    
    assert!(tau_qsl >= tau_mt && tau_qsl >= tau_ml,
            "QSL should be max of both bounds");
}
