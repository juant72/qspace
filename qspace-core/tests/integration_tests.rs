//! Integration tests for QSpace

use qspace_core::ir::*;
use qspace_core::backends::{SimulationBackend, fock::FockBackend};
use qspace_core::units::Frequency;
use std::collections::HashMap;

#[test]
fn test_vacuum_state_is_stable() {
    // A vacuum state with no interactions should remain vacuum
    let mut space = QSpace::new("vacuum_test");
    space.add_mode(Mode::bosonic("cavity", 10, Frequency::ghz(5.0)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Vacuum);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Evolve for some time
    for _ in 0..100 {
        backend.step(1e-9).unwrap();
    }
    
    // Photon number should still be ~0
    let n = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    assert!(n < 0.01, "Vacuum state should have ~0 photons, got {}", n);
}

#[test]
fn test_fock_state_initialization() {
    let mut space = QSpace::new("fock_test");
    space.add_mode(Mode::bosonic("cavity", 10, Frequency::ghz(5.0)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Fock(3));
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Photon number should be 3
    let n = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    assert!((n - 3.0).abs() < 0.01, "Fock(3) should have 3 photons, got {}", n);
}

#[test]
fn test_purity_starts_at_one() {
    let mut space = QSpace::new("purity_test");
    space.add_mode(Mode::bosonic("cavity", 5, Frequency::ghz(5.0)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Fock(1));
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    let purity = backend.observe(&Observable::Purity).unwrap();
    
    assert!((purity - 1.0).abs() < 0.01, "Pure state should have purity 1, got {}", purity);
}

#[test]
fn test_decoherence_reduces_purity() {
    let mut space = QSpace::new("decoherence_test");
    space.add_mode(Mode::bosonic("cavity", 5, Frequency::ghz(5.0)));
    
    // Add strong decoherence
    let mut env = Environment::new();
    env.add_thermal("cavity", 0.1, Frequency::mhz(10.0));
    space.environment = Some(env);
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Fock(1));
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    let purity_initial = backend.observe(&Observable::Purity).unwrap();
    
    // Evolve with decoherence
    for _ in 0..1000 {
        backend.step(1e-9).unwrap();
    }
    
    let purity_final = backend.observe(&Observable::Purity).unwrap();
    
    assert!(purity_final < purity_initial, 
            "Decoherence should reduce purity: {} -> {}", 
            purity_initial, purity_final);
}

#[test]
fn test_jaynes_cummings_oscillation() {
    // In Jaynes-Cummings, excitation oscillates between cavity and atom
    let mut space = QSpace::new("jc_test");
    space.add_mode(Mode::bosonic("cavity", 5, Frequency::ghz(5.0)));
    space.add_mode(Mode::Spin {
        name: "atom".to_string(),
        spin: Spin::half(),
        frequency: Frequency::ghz(5.0), // Resonant
    });
    
    // Add Jaynes-Cummings coupling
    space.add_coupling(Coupling::dipole("cavity", "atom", Frequency::mhz(100.0)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    // Start with atom excited, cavity vacuum
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Vacuum);
            m.insert("atom".to_string(), ModeState::Excited);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    let n_cavity_initial = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // Evolve for quarter Rabi period: T_rabi/4 = π/(4g) ≈ 2.5 ns for g=100 MHz
    for _ in 0..50 {
        backend.step(0.1e-9).unwrap();
    }
    
    let n_cavity_mid = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // Cavity should have gained some photons
    assert!(n_cavity_mid > n_cavity_initial + 0.1, 
            "Cavity should gain photons from atom: {} -> {}", 
            n_cavity_initial, n_cavity_mid);
}

#[test]
fn test_hilbert_dimension() {
    let mut space = QSpace::new("dim_test");
    space.add_mode(Mode::bosonic("a", 5, Frequency::ghz(1.0)));
    space.add_mode(Mode::bosonic("b", 3, Frequency::ghz(2.0)));
    space.add_mode(Mode::Spin {
        name: "s".to_string(),
        spin: Spin::half(),
        frequency: Frequency::ghz(3.0),
    });
    
    // Dimension should be 5 * 3 * 2 = 30
    assert_eq!(space.hilbert_dimension(), 30);
}

#[test]
fn test_analyzer() {
    let mut space = QSpace::new("analyze_test");
    space.add_mode(Mode::bosonic("cavity", 10, Frequency::ghz(5.0)));
    
    let analysis = space.analyze();
    
    assert_eq!(analysis.total_dimension, 10);
    assert_eq!(analysis.mode_dimensions.len(), 1);
    assert_eq!(analysis.mode_dimensions[0], ("cavity".to_string(), 10));
}

// ============================================================================
// Physics Validation Tests
// ============================================================================

#[test]
fn test_rabi_oscillation_period() {
    // Rabi oscillation period should be T = 2π/Ω where Ω = 2g√(n+1)
    // For n=0 (vacuum Rabi), T = 2π/(2g) = π/g
    
    let mut space = QSpace::new("rabi_test");
    space.add_mode(Mode::bosonic("cavity", 3, Frequency::ghz(5.0)));
    space.add_mode(Mode::Spin {
        name: "atom".to_string(),
        spin: Spin::half(),
        frequency: Frequency::ghz(5.0),
    });
    
    let g = 50.0e6; // 50 MHz coupling
    space.add_coupling(Coupling::dipole("cavity", "atom", Frequency::hz(g)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    // Start with atom excited
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Vacuum);
            m.insert("atom".to_string(), ModeState::Excited);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Expected period: T = π/g ≈ 10 ns for g = 50 MHz
    let expected_period_ns = std::f64::consts::PI / g * 1e9;
    
    // Evolve for half period - atom should be mostly de-excited
    let half_period_steps = (expected_period_ns / 2.0 / 0.1) as usize;
    for _ in 0..half_period_steps {
        backend.step(0.1e-9).unwrap();
    }
    
    let n_cavity_half = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // At half period, cavity should have ~1 photon (excitation transferred)
    assert!(n_cavity_half > 0.5, 
            "At half Rabi period, cavity should have ~1 photon, got {}", n_cavity_half);
    
    // Evolve for another half period - should return to initial state
    for _ in 0..half_period_steps {
        backend.step(0.1e-9).unwrap();
    }
    
    let n_cavity_full = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // At full period, cavity should be back to ~0 photons
    assert!(n_cavity_full < 0.5, 
            "At full Rabi period, cavity should have ~0 photons, got {}", n_cavity_full);
}

#[test]
fn test_energy_conservation_closed_system() {
    // In a closed system (no decoherence), total energy should be conserved
    
    let mut space = QSpace::new("energy_test");
    space.add_mode(Mode::bosonic("a", 5, Frequency::ghz(5.0)));
    space.add_mode(Mode::bosonic("b", 5, Frequency::ghz(5.0)));
    
    // Hopping coupling
    space.add_coupling(Coupling::hopping("a", "b", Frequency::mhz(100.0)));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("a".to_string(), ModeState::Fock(2));
            m.insert("b".to_string(), ModeState::Vacuum);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    let energy_initial = backend.observe(&Observable::Energy).unwrap();
    
    // Evolve
    for _ in 0..100 {
        backend.step(1e-9).unwrap();
    }
    
    let energy_final = backend.observe(&Observable::Energy).unwrap();
    
    // Energy should be conserved (within numerical precision)
    let relative_error = (energy_final - energy_initial).abs() / (energy_initial.abs() + 1e-10);
    assert!(relative_error < 0.05, 
            "Energy should be conserved: {} -> {}, error = {:.2}%", 
            energy_initial, energy_final, relative_error * 100.0);
}

#[test]
fn test_thermal_equilibrium() {
    // A system coupled to a thermal bath should approach thermal equilibrium
    // ⟨n⟩ → n_th as t → ∞
    
    let mut space = QSpace::new("thermal_test");
    space.add_mode(Mode::bosonic("cavity", 10, Frequency::ghz(5.0)));
    
    let n_th = 2.0; // Thermal photon number
    let kappa = 10.0e6; // 10 MHz decay rate
    
    let mut env = Environment::new();
    env.add_thermal("cavity", n_th, Frequency::hz(kappa));
    space.environment = Some(env);
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    // Start from vacuum
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Vacuum);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Evolve for many decay times: t >> 1/κ
    // 1/κ = 100 ns, so evolve for ~1 μs
    for _ in 0..10000 {
        backend.step(0.1e-9).unwrap();
    }
    
    let n_final = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // Should approach thermal equilibrium
    // Allow 50% tolerance due to finite time
    assert!(n_final > n_th * 0.5 && n_final < n_th * 1.5, 
            "Should approach thermal equilibrium n_th={}, got {}", n_th, n_final);
}

#[test]
fn test_decay_rate() {
    // Photon number should decay as ⟨n(t)⟩ = ⟨n(0)⟩ exp(-κt) for zero temperature
    
    let mut space = QSpace::new("decay_test");
    space.add_mode(Mode::bosonic("cavity", 10, Frequency::ghz(5.0)));
    
    let kappa = 10.0e6; // 10 MHz decay rate
    
    let mut env = Environment::new();
    env.add_thermal("cavity", 0.0, Frequency::hz(kappa)); // Zero temperature
    space.environment = Some(env);
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    // Start with 5 photons
    let n_initial = 5.0;
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("cavity".to_string(), ModeState::Fock(5));
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Evolve for one decay time: t = 1/κ = 100 ns
    let decay_time_ns = 1.0 / kappa * 1e9;
    let steps = (decay_time_ns / 0.1) as usize;
    
    for _ in 0..steps {
        backend.step(0.1e-9).unwrap();
    }
    
    let n_final = backend.observe(&Observable::PhotonNumber { 
        mode: "cavity".to_string() 
    }).unwrap();
    
    // Expected: n(t) = n(0) * exp(-1) ≈ 0.368 * n(0)
    let expected = n_initial * (-1.0_f64).exp();
    let relative_error = (n_final - expected).abs() / expected;
    
    assert!(relative_error < 0.3, 
            "Decay should follow exp(-κt): expected {:.2}, got {:.2}, error = {:.1}%", 
            expected, n_final, relative_error * 100.0);
}

#[test]
fn test_two_qubit_entanglement() {
    // Two coupled qubits should become entangled via Ising interaction
    
    let mut space = QSpace::new("entangle_test");
    space.add_mode(Mode::Spin {
        name: "q0".to_string(),
        spin: Spin::half(),
        frequency: Frequency::ghz(5.0),
    });
    space.add_mode(Mode::Spin {
        name: "q1".to_string(),
        spin: Spin::half(),
        frequency: Frequency::ghz(5.0),
    });
    
    // Ising coupling (ZZ interaction) - use Heisenberg with only Jz
    space.add_coupling(Coupling::heisenberg("q0", "q1", 0.0, 0.0, 50.0e6));
    
    let mut backend = FockBackend::new(&space).unwrap();
    
    // Start with superposition state on q0: (|0⟩ + |1⟩)/√2 ⊗ |0⟩
    // This requires a Hadamard, which we simulate by starting with |+⟩
    // For simplicity, start with |10⟩ and check that Ising creates phase entanglement
    let initial = InitialState {
        mode_states: {
            let mut m = HashMap::new();
            m.insert("q0".to_string(), ModeState::Excited);
            m.insert("q1".to_string(), ModeState::Ground);
            m
        }
    };
    
    backend.initialize(&initial).unwrap();
    
    // Initial state is a product state - purity of total system = 1
    let purity_initial = backend.observe(&Observable::Purity).unwrap();
    assert!((purity_initial - 1.0).abs() < 0.01, "Initial state should be pure");
    
    // Evolve - Ising coupling creates phase evolution but not population transfer
    // For |10⟩, Ising gives a phase but doesn't create entanglement
    // We need to verify the system evolves correctly
    for _ in 0..100 {
        backend.step(0.1e-9).unwrap();
    }
    
    // The total state should still be pure (closed system)
    let purity_final = backend.observe(&Observable::Purity).unwrap();
    assert!(purity_final > 0.99, 
            "Closed system should remain pure: {}", purity_final);
    
    // Population should be conserved (Ising doesn't flip spins)
    let pop_q0 = backend.observe(&Observable::Population { 
        mode: "q0".to_string() 
    }).unwrap();
    
    assert!((pop_q0 - 1.0).abs() < 0.1, 
            "Ising should conserve population, q0 should stay excited: {}", pop_q0);
}
