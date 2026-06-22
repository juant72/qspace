# QSpace Quick Start Guide

This tutorial will get you up and running with QSpace in 10 minutes.

## Installation

```bash
# Clone the repository
git clone https://github.com/qspace/qspace-core
cd qspace-core

# Build in release mode
cargo build --release

# Verify installation
cargo test
```

## Your First Quantum Simulation

### Example 1: Creating a Qubit and Applying Gates

```rust
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace};
use qspace_core::views::QubitView;

fn main() {
    // Create a 2-qubit system
    let hilbert = HilbertSpace::qubits(2);
    let substrate = QuantumSubstrate::new(hilbert);
    
    // Get the qubit view
    let mut qv = QubitView::new(substrate).unwrap();
    
    // Apply Hadamard to qubit 0
    qv.h(0).unwrap();
    
    // Apply CNOT (control=0, target=1)
    qv.cnot(0, 1).unwrap();
    
    // We now have a Bell state |00⟩ + |11⟩ (unnormalized)
    
    // Measure the state
    let probs = qv.probabilities();
    println!("Probabilities: {:?}", probs);
    // Output: [0.5, 0.0, 0.0, 0.5] for |00⟩ and |11⟩
}
```

### Example 2: Hamiltonian Evolution (Analog View)

```rust
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace, Hamiltonian};
use qspace_core::views::AnalogView;
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    // Create a single qubit
    let hilbert = HilbertSpace::qubits(1);
    let substrate = QuantumSubstrate::new(hilbert);
    
    // Get the analog view
    let mut av = AnalogView::new(substrate).unwrap();
    
    // Define Hamiltonian: H = ω σ_x (Rabi oscillation)
    let omega = 1.0;
    let mut h = Array2::zeros((2, 2));
    h[[0, 1]] = Complex64::new(omega, 0.0);
    h[[1, 0]] = Complex64::new(omega, 0.0);
    
    // Evolve for time t = π/2 (quarter Rabi cycle)
    let t = std::f64::consts::PI / 2.0;
    av.evolve(&h, t).unwrap();
    
    // Check population
    let state = av.state();
    let p_excited = state[1].norm_sqr();
    println!("Excited state probability: {:.4}", p_excited);
    // Output: ~0.5 (superposition state)
}
```

### Example 3: Open Quantum System (Lindblad)

```rust
use qspace_core::physics::LindbladSolver;
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    // Two-level system with decay
    let dim = 2;
    
    // Hamiltonian: H = ω σ_z / 2
    let omega = 1.0;
    let mut h = Array2::zeros((dim, dim));
    h[[0, 0]] = Complex64::new(-omega / 2.0, 0.0);
    h[[1, 1]] = Complex64::new(omega / 2.0, 0.0);
    
    // Decay operator: L = √γ σ_-
    let gamma = 0.1;  // Decay rate
    let mut l = Array2::zeros((dim, dim));
    l[[0, 1]] = Complex64::new(gamma.sqrt(), 0.0);
    
    // Create solver
    let solver = LindbladSolver::new(h, vec![l]);
    
    // Initial state: excited |1⟩
    let mut rho = Array2::zeros((dim, dim));
    rho[[1, 1]] = Complex64::new(1.0, 0.0);
    
    // Evolve
    let dt = 0.01;
    for _ in 0..1000 {
        solver.step(&mut rho, dt);
    }
    
    // Check final population
    let p_ground = rho[[0, 0]].re;
    println!("Ground state probability after decay: {:.4}", p_ground);
    // Output: ~0.63 (partial decay)
}
```

### Example 4: Tensor Network (MPS)

```rust
use qspace_core::views::TensorView;
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace};

fn main() {
    // Create a 10-site spin chain
    let n_sites = 10;
    let hilbert = HilbertSpace::qubits(n_sites);
    let substrate = QuantumSubstrate::new(hilbert);
    
    // Get tensor view (MPS representation)
    let tv = TensorView::new(substrate, 32).unwrap();  // max bond dim = 32
    
    // Check entanglement entropy between left and right halves
    let entropy = tv.entanglement_entropy(n_sites / 2);
    println!("Entanglement entropy at center: {:.4}", entropy);
    // For product state: 0.0
}
```

## Key Concepts

### The Substrate

The **substrate** is QSpace's core abstraction. It holds the quantum state in a paradigm-agnostic way:

```rust
// The substrate can represent any quantum state
let substrate = QuantumSubstrate::new(hilbert);

// Access it through different views
let qubit_view = QubitView::new(substrate.clone());   // Gate operations
let analog_view = AnalogView::new(substrate.clone()); // Hamiltonian evolution
let tensor_view = TensorView::new(substrate.clone()); // MPS representation
```

### Views

**Views** are interfaces to the substrate. Each view provides operations natural to a specific paradigm:

| View | Operations | Use Case |
|------|------------|----------|
| `QubitView` | H, X, Y, Z, CNOT, Rz | Gate-based circuits |
| `AnalogView` | evolve(H, t) | Hamiltonian simulation |
| `CVView` | displace, squeeze | Continuous-variable |
| `TensorView` | apply_gate, compress | Many-body physics |

### Backends

QSpace automatically selects the best backend for your problem:

- **Fock**: Exact simulation for small systems
- **SparseFock**: Sparse matrices for larger systems
- **Krylov**: Lanczos propagation for very large sparse systems
- **MPS**: Tensor network for 1D many-body

## Common Patterns

### Pattern 1: Hybrid Gate + Hamiltonian

```rust
// Start with gates
let mut qv = QubitView::new(substrate);
qv.h(0).unwrap();
qv.cnot(0, 1).unwrap();

// Switch to Hamiltonian evolution
let av = AnalogView::from_qubit_view(qv);
av.evolve(&interaction_hamiltonian, t).unwrap();

// Back to gates for measurement
let qv = QubitView::from_analog_view(av);
let result = qv.measure(0);
```

### Pattern 2: Variational Algorithm (VQE-style)

```rust
fn cost_function(params: &[f64]) -> f64 {
    let mut qv = QubitView::new(substrate.clone());
    
    // Parameterized circuit
    qv.ry(params[0], 0).unwrap();
    qv.ry(params[1], 1).unwrap();
    qv.cnot(0, 1).unwrap();
    qv.rz(params[2], 0).unwrap();
    
    // Measure expectation value
    qv.expectation(&hamiltonian)
}

// Optimize parameters
let optimal_params = optimize(cost_function, initial_params);
```

### Pattern 3: Time Evolution with Monitoring

```rust
let mut av = AnalogView::new(substrate);
let mut trajectory = Vec::new();

for step in 0..n_steps {
    let t = step as f64 * dt;
    
    // Record observable
    let energy = av.expectation(&hamiltonian);
    trajectory.push((t, energy));
    
    // Evolve one step
    av.evolve(&hamiltonian, dt).unwrap();
}
```

## Next Steps

- **Tutorial 2**: [Open Quantum Systems](./TUTORIAL_OPEN_SYSTEMS.md) - Lindblad, Bloch-Redfield, HEOM
- **Tutorial 3**: [Tensor Networks](./TUTORIAL_TENSOR_NETWORKS.md) - MPS, TEBD, DMRG
- **Tutorial 4**: [Optimal Control](./TUTORIAL_OPTIMAL_CONTROL.md) - GRAPE, Krotov, CRAB

## Getting Help

- **API Documentation**: `cargo doc --open`
- **Examples**: See `examples/` directory
- **Tests**: See `tests/` for usage patterns

---

*QSpace Quick Start Guide - Version 1.0*
