# Tutorial: Open Quantum Systems in QSpace

This tutorial covers simulation of open quantum systems—quantum systems interacting with an environment.

## Overview

QSpace provides multiple methods for open quantum system dynamics:

| Method | Use Case | Accuracy | Speed |
|--------|----------|----------|-------|
| **Lindblad** | Markovian, weak coupling | Good | Fast |
| **Bloch-Redfield** | Weak coupling, structured bath | Better | Medium |
| **HEOM** | Non-Markovian, strong coupling | Best | Slow |
| **Quantum Jump** | Trajectories, measurement | Exact | Variable |
| **Stochastic Schrödinger** | Continuous monitoring | Exact | Variable |

## 1. Lindblad Master Equation

The Lindblad equation describes Markovian (memoryless) evolution:

$$\frac{d\rho}{dt} = -i[H, \rho] + \sum_k \gamma_k \left( L_k \rho L_k^\dagger - \frac{1}{2}\{L_k^\dagger L_k, \rho\} \right)$$

### Example: T1 Decay (Amplitude Damping)

```rust
use qspace_core::physics::LindbladSolver;
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    let dim = 2;
    
    // System Hamiltonian: H = ω σ_z / 2
    let omega = 1.0;
    let mut h = Array2::zeros((dim, dim));
    h[[0, 0]] = Complex64::new(-omega / 2.0, 0.0);
    h[[1, 1]] = Complex64::new(omega / 2.0, 0.0);
    
    // T1 decay: L = √(1/T1) σ_-
    let t1 = 10.0;  // T1 time
    let gamma = 1.0 / t1;
    let mut l_decay = Array2::zeros((dim, dim));
    l_decay[[0, 1]] = Complex64::new(gamma.sqrt(), 0.0);
    
    let solver = LindbladSolver::new(h, vec![l_decay]);
    
    // Start in excited state
    let mut rho = Array2::zeros((dim, dim));
    rho[[1, 1]] = Complex64::new(1.0, 0.0);
    
    // Evolve and track population
    let dt = 0.1;
    let n_steps = 200;
    
    println!("Time\tP(excited)");
    for step in 0..=n_steps {
        let t = step as f64 * dt;
        let p_excited = rho[[1, 1]].re;
        
        // Analytical: P(t) = exp(-t/T1)
        let p_analytical = (-t / t1).exp();
        
        println!("{:.1}\t{:.4}\t(analytical: {:.4})", t, p_excited, p_analytical);
        
        if step < n_steps {
            solver.step(&mut rho, dt);
        }
    }
}
```

### Example: T2 Dephasing (Pure Dephasing)

```rust
// T2 dephasing: L = √(1/T2) σ_z
let t2 = 5.0;
let gamma_phi = 1.0 / t2;
let mut l_dephase = Array2::zeros((dim, dim));
l_dephase[[0, 0]] = Complex64::new(gamma_phi.sqrt(), 0.0);
l_dephase[[1, 1]] = Complex64::new(-gamma_phi.sqrt(), 0.0);

// Combined T1 + T2
let solver = LindbladSolver::new(h, vec![l_decay, l_dephase]);
```

### Example: Thermal Equilibration

```rust
// Thermal bath at temperature T
let temperature = 1.0;  // in units where kB = 1
let beta = 1.0 / temperature;

// Detailed balance: γ_up / γ_down = exp(-βω)
let n_thermal = 1.0 / ((beta * omega).exp() - 1.0);  // Bose-Einstein
let gamma_down = gamma * (n_thermal + 1.0);
let gamma_up = gamma * n_thermal;

// Decay (emission)
let mut l_down = Array2::zeros((dim, dim));
l_down[[0, 1]] = Complex64::new(gamma_down.sqrt(), 0.0);

// Excitation (absorption)
let mut l_up = Array2::zeros((dim, dim));
l_up[[1, 0]] = Complex64::new(gamma_up.sqrt(), 0.0);

let solver = LindbladSolver::new(h, vec![l_down, l_up]);

// Steady state should be thermal: ρ_11/ρ_00 = exp(-βω)
```

## 2. Bloch-Redfield Master Equation

For structured environments where the bath spectral density matters:

```rust
use qspace_core::physics::{BlochRedfieldSolver, BlochRedfieldConfig, SpectralDensity};
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    // Configuration
    let config = BlochRedfieldConfig {
        temperature: 1.0,
        secular: true,       // Use secular approximation
        secular_cutoff: 0.1,
        dt: 0.01,
    };
    
    // Two-level system
    let mut h_sys = Array2::zeros((2, 2));
    h_sys[[0, 0]] = Complex64::new(-0.5, 0.0);
    h_sys[[1, 1]] = Complex64::new(0.5, 0.0);
    
    // System-bath coupling: σ_x
    let mut coupling = Array2::zeros((2, 2));
    coupling[[0, 1]] = Complex64::new(1.0, 0.0);
    coupling[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Ohmic spectral density: J(ω) = η ω exp(-ω/ω_c)
    let spectral = SpectralDensity::Ohmic { 
        eta: 0.1,      // Coupling strength
        omega_c: 10.0  // Cutoff frequency
    };
    
    let solver = BlochRedfieldSolver::new(config, h_sys, coupling, spectral);
    
    // Initial state: excited
    let mut rho = Array2::zeros((2, 2));
    rho[[1, 1]] = Complex64::new(1.0, 0.0);
    
    // Evolve
    let trajectory = solver.evolve(rho, 20.0);
    
    for (t, state) in trajectory.iter().step_by(100) {
        println!("t = {:.1}: P(excited) = {:.4}", t, state[[1, 1]].re);
    }
}
```

### Spectral Density Types

```rust
// Ohmic: J(ω) = η ω exp(-ω/ω_c)
SpectralDensity::Ohmic { eta: 0.1, omega_c: 10.0 }

// Super-Ohmic: J(ω) = η ω^s exp(-ω/ω_c), s > 1
SpectralDensity::SuperOhmic { eta: 0.1, s: 3.0, omega_c: 10.0 }

// Sub-Ohmic: J(ω) = η ω^s exp(-ω/ω_c), 0 < s < 1
SpectralDensity::SubOhmic { eta: 0.1, s: 0.5, omega_c: 10.0 }

// Lorentzian: J(ω) = λ γ ω / ((ω - ω_0)² + γ²)
SpectralDensity::Lorentzian { lambda: 0.1, gamma: 1.0, omega_0: 5.0 }

// Debye: J(ω) = λ ω³ / ω_D³ for ω < ω_D
SpectralDensity::Debye { lambda: 0.1, omega_d: 10.0 }
```

## 3. HEOM (Hierarchical Equations of Motion)

For non-Markovian dynamics with memory effects:

```rust
use qspace_core::physics::{HEOMSolver, HEOMConfig, DrudeLorentzBath};
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    // Drude-Lorentz bath
    let bath = DrudeLorentzBath {
        lambda: 0.5,    // Reorganization energy
        gamma: 1.0,     // Bath relaxation rate
        temperature: 1.0,
    };
    
    // HEOM configuration
    let config = HEOMConfig {
        n_matsubara: 5,     // Number of Matsubara frequencies
        hierarchy_depth: 4, // Truncation depth
        dt: 0.01,
    };
    
    // System Hamiltonian
    let mut h_sys = Array2::zeros((2, 2));
    h_sys[[0, 1]] = Complex64::new(1.0, 0.0);  // Tunneling
    h_sys[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Coupling operator (σ_z)
    let mut coupling = Array2::zeros((2, 2));
    coupling[[0, 0]] = Complex64::new(1.0, 0.0);
    coupling[[1, 1]] = Complex64::new(-1.0, 0.0);
    
    let solver = HEOMSolver::new(config, h_sys, coupling, bath);
    
    // Initial state
    let mut rho = Array2::zeros((2, 2));
    rho[[0, 0]] = Complex64::new(1.0, 0.0);
    
    // Evolve
    let trajectory = solver.evolve(rho, 10.0);
    
    // HEOM captures non-Markovian oscillations
    for (t, state) in trajectory {
        println!("t = {:.2}: P(0) = {:.4}", t, state[[0, 0]].re);
    }
}
```

## 4. Quantum Jump Method (Monte Carlo Wave Function)

For trajectory-based simulation:

```rust
use qspace_core::physics::{QuantumJumpSolver, StochasticConfig};
use ndarray::{Array1, Array2};
use num_complex::Complex64;

fn main() {
    let config = StochasticConfig {
        dt: 0.01,
        n_trajectories: 100,
        seed: Some(42),
    };
    
    // Hamiltonian
    let mut h = Array2::zeros((2, 2));
    h[[0, 1]] = Complex64::new(1.0, 0.0);
    h[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Jump operator
    let gamma = 0.1;
    let mut l = Array2::zeros((2, 2));
    l[[0, 1]] = Complex64::new(gamma.sqrt(), 0.0);
    
    let solver = QuantumJumpSolver::new(config, h, vec![l]);
    
    // Initial state: |1⟩
    let mut psi = Array1::zeros(2);
    psi[1] = Complex64::new(1.0, 0.0);
    
    // Run single trajectory
    let result = solver.run_trajectory(psi.clone(), 10.0);
    
    println!("Trajectory with {} jumps", result.jump_times.len());
    for (i, t) in result.jump_times.iter().enumerate() {
        println!("  Jump {} at t = {:.3}", i + 1, t);
    }
    
    // Run ensemble and average
    let ensemble = solver.run_ensemble(psi, 10.0);
    
    println!("\nEnsemble average:");
    println!("  Mean P(excited) at t=10: {:.4}", ensemble.mean_populations[1]);
    println!("  Std dev: {:.4}", ensemble.std_populations[1]);
}
```

## 5. Floquet Theory (Periodic Driving)

For periodically driven systems:

```rust
use qspace_core::physics::{FloquetSolver, FloquetConfig};
use ndarray::Array2;
use num_complex::Complex64;
use std::f64::consts::PI;

fn main() {
    let period = 2.0 * PI;  // Driving period
    
    let config = FloquetConfig {
        period,
        n_steps: 100,  // Steps per period for propagator
    };
    
    // Time-dependent Hamiltonian: H(t) = ω σ_z + A cos(Ωt) σ_x
    let omega = 1.0;
    let amplitude = 0.5;
    let drive_freq = 2.0 * PI / period;
    
    let h_func = |t: f64| {
        let mut h = Array2::zeros((2, 2));
        h[[0, 0]] = Complex64::new(-omega / 2.0, 0.0);
        h[[1, 1]] = Complex64::new(omega / 2.0, 0.0);
        let drive = amplitude * (drive_freq * t).cos();
        h[[0, 1]] = Complex64::new(drive, 0.0);
        h[[1, 0]] = Complex64::new(drive, 0.0);
        h
    };
    
    let solver = FloquetSolver::new(config);
    
    // Compute Floquet propagator U(T)
    let propagator = solver.compute_propagator(&h_func);
    
    // Extract quasi-energies
    let modes = solver.compute_floquet_modes(&propagator);
    
    println!("Floquet quasi-energies:");
    for (i, mode) in modes.iter().enumerate() {
        println!("  ε_{} = {:.4}", i, mode.quasi_energy);
    }
    
    // Effective Hamiltonian
    let h_eff = solver.effective_hamiltonian(&propagator);
    println!("\nEffective Hamiltonian diagonal:");
    println!("  H_eff[0,0] = {:.4}", h_eff[[0, 0]].re);
    println!("  H_eff[1,1] = {:.4}", h_eff[[1, 1]].re);
}
```

## 6. Comparing Methods

Here's when to use each method:

| Scenario | Recommended Method |
|----------|-------------------|
| Fast decay, no memory | Lindblad |
| Structured bath, weak coupling | Bloch-Redfield |
| Strong coupling, memory effects | HEOM |
| Individual trajectories needed | Quantum Jump |
| Continuous measurement | Stochastic Schrödinger |
| Periodic driving | Floquet |

### Validation Example

```rust
// Compare Lindblad and Quantum Jump for same system
// They should give the same ensemble average

let lindblad_result = lindblad_solver.evolve(rho, t_final);
let jump_ensemble = jump_solver.run_ensemble(psi, t_final);

// Convert jump ensemble to density matrix
let rho_jump = jump_ensemble.to_density_matrix();

// Compare
let error = (&lindblad_result - &rho_jump).mapv(|x| x.norm()).sum();
assert!(error < 1e-2, "Methods should agree");
```

## Summary

QSpace provides a complete toolkit for open quantum systems:

1. **Lindblad**: Fast, Markovian, good for most cases
2. **Bloch-Redfield**: Better for structured environments
3. **HEOM**: Gold standard for non-Markovian dynamics
4. **Quantum Jump**: When you need trajectories
5. **Floquet**: For periodic driving

All methods are validated against analytical solutions and QuTiP.

---

*Next: [Tutorial 3: Tensor Networks](./TUTORIAL_TENSOR_NETWORKS.md)*
