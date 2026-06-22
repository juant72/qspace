# Tutorial: Optimal Control in QSpace

This tutorial covers quantum optimal control—designing pulses to achieve desired quantum operations.

## Overview

QSpace provides three optimal control algorithms:

| Algorithm | Type | Best For |
|-----------|------|----------|
| **GRAPE** | Gradient-based | Fast convergence, smooth pulses |
| **Krotov** | Monotonic | Guaranteed improvement |
| **CRAB** | Gradient-free | Experimental constraints |

## 1. Problem Setup

The goal is to find control pulses $u_k(t)$ that drive a quantum system from initial state to target:

**Hamiltonian**: $H(t) = H_0 + \sum_k u_k(t) H_k$

**Objective**: Maximize fidelity $F = |\langle\psi_{target}|U(T)|\psi_0\rangle|^2$

Or for unitary gates: $F = \frac{1}{d^2}|Tr(U_{target}^\dagger U(T))|^2$

## 2. GRAPE (Gradient Ascent Pulse Engineering)

GRAPE uses analytical gradients for fast optimization.

### Example: Implementing a NOT Gate

```rust
use qspace_core::physics::{GRAPEOptimizer, OptimalControlConfig};
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    // Configuration
    let config = OptimalControlConfig {
        n_steps: 100,           // Time discretization
        total_time: 10.0,       // Total gate time
        max_iterations: 500,    // Optimization iterations
        tolerance: 1e-4,        // Convergence criterion
        learning_rate: 0.1,     // Gradient step size
        max_amplitude: 2.0,     // Pulse amplitude limit
        lambda_reg: 0.001,      // Regularization (smooth pulses)
    };
    
    // Drift Hamiltonian: H_0 = ω σ_z / 2
    let omega = 1.0;
    let mut h_drift = Array2::zeros((2, 2));
    h_drift[[0, 0]] = Complex64::new(-omega / 2.0, 0.0);
    h_drift[[1, 1]] = Complex64::new(omega / 2.0, 0.0);
    
    // Control Hamiltonian: H_1 = σ_x (we control the x-drive)
    let mut h_control = Array2::zeros((2, 2));
    h_control[[0, 1]] = Complex64::new(1.0, 0.0);
    h_control[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Target: X gate (NOT gate)
    let mut target = Array2::zeros((2, 2));
    target[[0, 1]] = Complex64::new(1.0, 0.0);
    target[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Create optimizer
    let optimizer = GRAPEOptimizer::new(
        config,
        h_drift,
        vec![h_control],
        target,
    );
    
    // Run optimization
    let result = optimizer.optimize();
    
    println!("GRAPE Optimization Results:");
    println!("  Final fidelity: {:.6}", result.fidelity);
    println!("  Iterations: {}", result.iterations);
    println!("  Converged: {}", result.converged);
    
    // Plot pulse shape
    println!("\nOptimized pulse (first 10 steps):");
    for i in 0..10 {
        println!("  t={:.2}: u = {:.4}", 
            i as f64 * config.total_time / config.n_steps as f64,
            result.pulses[[0, i]]
        );
    }
}
```

### Example: Two-Qubit CNOT Gate

```rust
fn main() {
    let config = OptimalControlConfig {
        n_steps: 200,
        total_time: 20.0,
        max_iterations: 1000,
        tolerance: 1e-3,
        learning_rate: 0.05,
        max_amplitude: 1.0,
        lambda_reg: 0.01,
    };
    
    // Two-qubit system (4x4 matrices)
    let dim = 4;
    
    // Drift: H_0 = ω_1 σ_z⊗I + ω_2 I⊗σ_z + J σ_z⊗σ_z
    let omega1 = 1.0;
    let omega2 = 1.2;  // Slightly detuned
    let j_coupling = 0.1;
    
    let h_drift = build_two_qubit_drift(omega1, omega2, j_coupling);
    
    // Controls: σ_x⊗I and I⊗σ_x (individual qubit drives)
    let h_control1 = kron(&sigma_x(), &eye(2));
    let h_control2 = kron(&eye(2), &sigma_x());
    
    // Target: CNOT
    let target = cnot_matrix();
    
    let optimizer = GRAPEOptimizer::new(
        config,
        h_drift,
        vec![h_control1, h_control2],
        target,
    );
    
    let result = optimizer.optimize();
    
    println!("CNOT gate optimization:");
    println!("  Fidelity: {:.4}", result.fidelity);
    
    // Verify gate action
    // |00⟩ → |00⟩, |01⟩ → |01⟩, |10⟩ → |11⟩, |11⟩ → |10⟩
}
```

## 3. Krotov Method

Krotov guarantees monotonic improvement in fidelity.

### Example: State Transfer

```rust
use qspace_core::physics::{KrotovOptimizer, OptimalControlConfig};
use ndarray::Array1;
use num_complex::Complex64;

fn main() {
    let config = OptimalControlConfig {
        n_steps: 100,
        total_time: 5.0,
        max_iterations: 200,
        tolerance: 1e-4,
        learning_rate: 0.5,      // Krotov step size
        max_amplitude: 2.0,
        lambda_reg: 0.1,         // Krotov regularization
    };
    
    // System Hamiltonian
    let mut h_drift = Array2::zeros((2, 2));
    h_drift[[0, 0]] = Complex64::new(-0.5, 0.0);
    h_drift[[1, 1]] = Complex64::new(0.5, 0.0);
    
    let mut h_control = Array2::zeros((2, 2));
    h_control[[0, 1]] = Complex64::new(1.0, 0.0);
    h_control[[1, 0]] = Complex64::new(1.0, 0.0);
    
    // Initial state: |0⟩
    let initial = Array1::from_vec(vec![
        Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0),
    ]);
    
    // Target state: |1⟩
    let target = Array1::from_vec(vec![
        Complex64::new(0.0, 0.0),
        Complex64::new(1.0, 0.0),
    ]);
    
    let optimizer = KrotovOptimizer::new(
        config,
        h_drift,
        vec![h_control],
        initial,
        target,
    );
    
    let result = optimizer.optimize();
    
    println!("Krotov State Transfer:");
    println!("  Final fidelity: {:.6}", result.fidelity);
    println!("  Iterations: {}", result.iterations);
    
    // Krotov should show monotonic improvement
    println!("\nFidelity progression:");
    for (i, f) in result.fidelity_history.iter().enumerate().step_by(20) {
        println!("  Iteration {}: F = {:.4}", i, f);
    }
}
```

### Krotov for Robust Control

```rust
// Optimize for robustness against parameter uncertainty
fn robust_krotov() {
    // Sample multiple parameter values
    let omega_samples = vec![0.9, 1.0, 1.1];  // ±10% uncertainty
    
    // Average fidelity over samples
    let avg_fidelity = |pulses: &Array2<f64>| {
        omega_samples.iter()
            .map(|&omega| evaluate_fidelity(pulses, omega))
            .sum::<f64>() / omega_samples.len() as f64
    };
    
    // Optimize average fidelity
    // (Requires custom Krotov implementation)
}
```

## 4. CRAB (Chopped Random Basis)

CRAB uses randomized basis functions—good for experimental constraints.

### Example: Bandwidth-Limited Pulses

```rust
use qspace_core::physics::{CRABOptimizer, OptimalControlConfig};

fn main() {
    let config = OptimalControlConfig {
        n_steps: 100,
        total_time: 10.0,
        max_iterations: 500,
        tolerance: 1e-3,
        learning_rate: 0.1,
        max_amplitude: 1.0,
        lambda_reg: 0.0,
    };
    
    // Number of Fourier components (controls bandwidth)
    let n_basis = 5;  // Low = smooth pulses, High = more flexibility
    
    let optimizer = CRABOptimizer::new(
        config,
        h_drift,
        vec![h_control],
        target,
        n_basis,
    );
    
    let result = optimizer.optimize();
    
    println!("CRAB Optimization:");
    println!("  Fidelity: {:.4}", result.fidelity);
    println!("  Basis functions: {}", n_basis);
    
    // CRAB pulses are naturally smooth due to Fourier basis
    // Good for experimental implementation
}
```

### CRAB with Constraints

```rust
// CRAB naturally handles:
// 1. Bandwidth limits (via n_basis)
// 2. Smooth turn-on/off (via envelope)
// 3. Amplitude limits (via max_amplitude)

// The pulse is: u(t) = envelope(t) * Σ (a_n cos(ω_n t) + b_n sin(ω_n t))
// where envelope(t) = sin²(πt/T) ensures smooth edges
```

## 5. Comparing Methods

### When to Use Each

| Scenario | Recommended |
|----------|-------------|
| Fast optimization needed | GRAPE |
| Must guarantee improvement | Krotov |
| Experimental constraints | CRAB |
| High-dimensional system | GRAPE |
| Robust control | Krotov + sampling |
| Limited bandwidth | CRAB |

### Benchmark: X Gate

```rust
fn benchmark_methods() {
    let configs = vec![
        ("GRAPE", grape_optimizer),
        ("Krotov", krotov_optimizer),
        ("CRAB", crab_optimizer),
    ];
    
    println!("Method\t\tFidelity\tIterations\tTime(ms)");
    
    for (name, optimizer) in configs {
        let start = std::time::Instant::now();
        let result = optimizer.optimize();
        let elapsed = start.elapsed().as_millis();
        
        println!("{}\t\t{:.6}\t{}\t\t{}", 
            name, result.fidelity, result.iterations, elapsed);
    }
}

// Typical results:
// GRAPE     0.9999    150    50
// Krotov    0.9998    200    80
// CRAB      0.9950    300    120
```

## 6. Advanced Topics

### Pulse Shaping

```rust
// Apply Gaussian filter for smoother pulses
fn smooth_pulse(pulse: &Array1<f64>, sigma: f64) -> Array1<f64> {
    // Gaussian convolution
    let kernel = gaussian_kernel(sigma);
    convolve(pulse, &kernel)
}

// Apply after optimization
let smooth_pulses = result.pulses.map_axis(Axis(1), |p| smooth_pulse(&p, 2.0));
```

### Multi-Objective Optimization

```rust
// Optimize fidelity AND pulse energy
fn multi_objective(pulses: &Array2<f64>) -> f64 {
    let fidelity = compute_fidelity(pulses);
    let energy = pulses.mapv(|x| x * x).sum();
    
    // Weighted sum
    let alpha = 0.9;  // Fidelity weight
    let beta = 0.1;   // Energy weight
    
    alpha * fidelity - beta * energy
}
```

### Time-Optimal Control

```rust
// Find minimum time for given fidelity
fn time_optimal() {
    let target_fidelity = 0.999;
    
    for total_time in [1.0, 2.0, 5.0, 10.0, 20.0] {
        let config = OptimalControlConfig {
            total_time,
            ..default_config
        };
        
        let result = GRAPEOptimizer::new(config, ...).optimize();
        
        if result.fidelity >= target_fidelity {
            println!("Minimum time for F≥{}: T = {}", target_fidelity, total_time);
            break;
        }
    }
}
```

## 7. Practical Tips

### Initialization

```rust
// Good initialization speeds convergence
// Option 1: Zero pulses (simple)
let pulses = Array2::zeros((n_controls, n_steps));

// Option 2: Random small pulses
let pulses = Array2::from_shape_fn((n_controls, n_steps), |_| 
    0.1 * (2.0 * rand() - 1.0)
);

// Option 3: Analytical guess (if available)
let pulses = analytical_pulse_guess(target);
```

### Convergence Issues

```rust
// If not converging:
// 1. Increase total_time (more room for control)
// 2. Decrease learning_rate (more stable)
// 3. Increase max_amplitude (more control authority)
// 4. Add regularization (smoother landscape)

let config = OptimalControlConfig {
    total_time: 20.0,        // Longer
    learning_rate: 0.01,     // Smaller
    max_amplitude: 5.0,      // Larger
    lambda_reg: 0.01,        // Regularize
    ..default
};
```

### Validation

```rust
// Always verify the optimized pulse
fn validate_pulse(result: &OptimalControlResult) {
    // 1. Check fidelity
    assert!(result.fidelity > 0.99, "Fidelity too low");
    
    // 2. Check pulse constraints
    let max_amp = result.pulses.mapv(|x| x.abs()).fold(0.0, f64::max);
    assert!(max_amp <= config.max_amplitude, "Amplitude exceeded");
    
    // 3. Simulate and verify
    let final_state = simulate_with_pulse(&result.pulses);
    let actual_fidelity = overlap(&final_state, &target);
    assert!((actual_fidelity - result.fidelity).abs() < 1e-6);
}
```

## 8. Example: Complete Workflow

```rust
use qspace_core::physics::*;

fn main() {
    // 1. Define system
    let h_drift = qubit_drift(1.0);
    let h_controls = vec![sigma_x(), sigma_y()];
    let target = hadamard_gate();
    
    // 2. Configure optimization
    let config = OptimalControlConfig {
        n_steps: 100,
        total_time: 5.0,
        max_iterations: 500,
        tolerance: 1e-4,
        learning_rate: 0.1,
        max_amplitude: 2.0,
        lambda_reg: 0.001,
    };
    
    // 3. Try GRAPE first (fastest)
    let grape = GRAPEOptimizer::new(config.clone(), h_drift.clone(), 
                                     h_controls.clone(), target.clone());
    let result = grape.optimize();
    
    println!("GRAPE: F = {:.4}", result.fidelity);
    
    // 4. If needed, refine with Krotov
    if result.fidelity < 0.999 {
        let krotov = KrotovOptimizer::new(config, h_drift, h_controls, 
                                          initial_state, target_state);
        let result = krotov.optimize();
        println!("Krotov: F = {:.4}", result.fidelity);
    }
    
    // 5. Validate
    validate_pulse(&result);
    
    // 6. Export for experiment
    export_pulse(&result.pulses, "optimized_pulse.csv");
}
```

## Summary

QSpace optimal control provides:

1. **GRAPE**: Fast gradient-based optimization
2. **Krotov**: Guaranteed monotonic convergence
3. **CRAB**: Bandwidth-limited, experiment-friendly

All methods support:
- Multiple control fields
- Amplitude constraints
- Regularization for smooth pulses
- Fidelity tracking

---

*This completes the QSpace tutorial series.*
