# QSpace API Reference

This document provides a comprehensive reference for the QSpace API, organized by module.

## Table of Contents

1. [Substrate Module](#substrate-module)
2. [Views Module](#views-module)
3. [Backends Module](#backends-module)
4. [Physics Module](#physics-module)
5. [External Backends](#external-backends)

---

## Substrate Module

The substrate module implements the paradigm-agnostic quantum core.

### `HilbertSpace`

Represents the mathematical arena for quantum states.

```rust
use qspace_core::substrate::HilbertSpace;

// Create a tensor product space
let space = HilbertSpace::new(&[2, 2, 2]);  // 3 qubits
assert_eq!(space.dimension(), 8);

// Access subsystem information
let dims = space.subsystem_dims();  // [2, 2, 2]
let n_subsystems = space.num_subsystems();  // 3

// Index conversion
let flat = space.multi_to_flat(&[1, 0, 1]);  // 5
let multi = space.flat_to_multi(5);  // [1, 0, 1]
```

**Mathematical Background:**

The Hilbert space H is constructed as a tensor product:

H = H₁ ⊗ H₂ ⊗ ... ⊗ Hₙ

where dim(Hᵢ) = dᵢ and dim(H) = ∏ᵢ dᵢ.

### `QuantumState`

Represents pure or mixed quantum states.

```rust
use qspace_core::substrate::{QuantumState, PureState, MixedState};

// Pure state |ψ⟩
let psi = QuantumState::vacuum(4);  // |0000⟩

// Mixed state ρ
let rho = QuantumState::maximally_mixed(4);  // I/4

// State properties
let purity = state.purity();  // Tr(ρ²)
let entropy = state.entropy();  // -Tr(ρ log ρ)

// Convert pure to density matrix
let density = pure_state.to_density_matrix();
```

**Mathematical Background:**

- Pure state: |ψ⟩ ∈ H with ⟨ψ|ψ⟩ = 1
- Mixed state: ρ ∈ L(H) with Tr(ρ) = 1, ρ ≥ 0
- Purity: γ = Tr(ρ²), where γ = 1 for pure states
- Von Neumann entropy: S = -Tr(ρ log ρ)

### `Operator`

Represents linear operators on Hilbert space.

```rust
use qspace_core::substrate::Operator;

// Create from matrix
let op = Operator::new(matrix);

// Operator properties
let is_hermitian = op.is_hermitian();
let is_unitary = op.is_unitary();

// Operations
let adjoint = op.adjoint();  // O†
let product = op1.mul(&op2);  // O₁O₂
let commutator = op1.commutator(&op2);  // [O₁, O₂]
```

### `Hamiltonian`

Generator of time evolution.

```rust
use qspace_core::substrate::{Hamiltonian, HamiltonianBuilder};

// From matrix
let h = Hamiltonian::new(matrix);

// Using builder
let h = HamiltonianBuilder::two_level(omega);  // ℏω σ_z/2
let h = HamiltonianBuilder::harmonic_oscillator(omega);  // ℏω(a†a + 1/2)
let h = HamiltonianBuilder::jaynes_cummings(omega_c, omega_a, g);
let h = HamiltonianBuilder::ising_chain(n, j, h);
```

**Mathematical Background:**

The Hamiltonian H generates unitary evolution via:

|ψ(t)⟩ = exp(-iHt/ℏ)|ψ(0)⟩

### `QuantumSubstrate`

The central object combining all substrate components.

```rust
use qspace_core::substrate::QuantumSubstrate;

let substrate = QuantumSubstrate::new(hilbert)
    .with_state(initial_state)
    .with_hamiltonian(hamiltonian)
    .with_environment(environment);

// Access components
let state = substrate.state();
let hilbert = substrate.hilbert();

// Evolution
substrate.evolve(dt)?;

// Entanglement analysis
let ent = substrate.entanglement();
```

---

## Views Module

Views provide paradigm-specific interfaces to the substrate.

### `QuantumView` Trait

Base trait for all views.

```rust
pub trait QuantumView: Sized {
    fn from_substrate(substrate: QuantumSubstrate) -> Result<Self>;
    fn substrate(&self) -> &QuantumSubstrate;
    fn substrate_mut(&mut self) -> &mut QuantumSubstrate;
    fn into_substrate(self) -> QuantumSubstrate;
    fn paradigm_name(&self) -> &'static str;
    fn is_compatible(substrate: &QuantumSubstrate) -> bool;
}
```

### `QubitView`

Gate-based quantum computing paradigm.

```rust
use qspace_core::views::{QubitView, Gate};

let mut qubits = QubitView::new(3)?;  // 3 qubits

// Single-qubit gates
qubits.apply(Gate::H, 0)?;   // Hadamard
qubits.apply(Gate::X, 1)?;   // Pauli-X
qubits.apply(Gate::Rz(theta), 2)?;  // Z-rotation

// Two-qubit gates
qubits.apply2(Gate::CNOT, 0, 1)?;  // Controlled-NOT
qubits.apply2(Gate::CZ, 1, 2)?;    // Controlled-Z

// Measurement
let outcomes = qubits.measure_all()?;
let prob = qubits.probability(0, 1);  // P(qubit 0 = |1⟩)
```

**Available Gates:**

| Gate | Matrix | Description |
|------|--------|-------------|
| `H` | (X+Z)/√2 | Hadamard |
| `X` | σₓ | Pauli-X (NOT) |
| `Y` | σᵧ | Pauli-Y |
| `Z` | σᵤ | Pauli-Z |
| `S` | diag(1,i) | Phase gate |
| `T` | diag(1,e^{iπ/4}) | T gate |
| `Rx(θ)` | exp(-iθX/2) | X rotation |
| `Ry(θ)` | exp(-iθY/2) | Y rotation |
| `Rz(θ)` | exp(-iθZ/2) | Z rotation |
| `CNOT` | |00⟩⟨00|+|01⟩⟨01|+|11⟩⟨10|+|10⟩⟨11| | Controlled-NOT |
| `CZ` | diag(1,1,1,-1) | Controlled-Z |

### `CVView`

Continuous-variable (Gaussian) quantum computing.

```rust
use qspace_core::views::{CVView, GaussianOp, CVState};

let mut cv = CVView::new(2, 20)?;  // 2 modes, cutoff 20

// Prepare states
cv.prepare(0, CVState::Coherent(alpha))?;
cv.prepare(1, CVState::Squeezed { r: 0.5, phi: 0.0 })?;

// Gaussian operations
cv.apply(GaussianOp::Displacement { alpha }, 0)?;
cv.apply(GaussianOp::Squeezing { r, phi }, 0)?;
cv.apply(GaussianOp::Rotation { theta }, 0)?;
cv.apply2(GaussianOp::BeamSplitter { theta, phi }, 0, 1)?;

// Observables
let n = cv.mean_photon_number(0);  // ⟨a†a⟩
let x = cv.mean_x(0);  // ⟨x⟩ = ⟨a+a†⟩/√2
let var_x = cv.variance_x(0);  // Var(x)
```

**Mathematical Background:**

Gaussian states are fully characterized by first and second moments:
- Displacement: d = (⟨x₁⟩, ⟨p₁⟩, ⟨x₂⟩, ⟨p₂⟩, ...)
- Covariance: V_{ij} = ⟨{Rᵢ, Rⱼ}⟩/2 - ⟨Rᵢ⟩⟨Rⱼ⟩

### `TensorView`

Matrix Product State representation.

```rust
use qspace_core::views::TensorView;

let mut mps = TensorView::new(10, 2, 32)?;  // 10 sites, dim 2, max bond 32

// Apply gates
mps.apply_local(site, &gate)?;
mps.apply_two_site(site, &gate)?;

// Compression
mps.compress(16)?;  // Reduce bond dimension

// Properties
let chi = mps.bond_dim(5);  // Bond dimension at site 5
let entropy = mps.entanglement_entropy(5);  // Entanglement at cut
let params = mps.num_parameters();  // Total parameters
```

**Mathematical Background:**

An MPS represents a state as:

|ψ⟩ = Σ_{s₁...sₙ} A^{s₁}A^{s₂}...A^{sₙ} |s₁s₂...sₙ⟩

where A^{sᵢ} are matrices of dimension χᵢ × χᵢ₊₁.

### `FieldView`

Quantum fields on a lattice.

```rust
use qspace_core::views::FieldView;

// Create lattice
let mut field = FieldView::chain(10, 4)?;  // 1D chain, 4 local states
let mut field = FieldView::square(5, 5, 3)?;  // 5×5 square, 3 local states

// Build Hamiltonians
field.tight_binding(t, mu, periodic)?;
field.bose_hubbard(t, u, mu, periodic)?;

// Observables
let n = field.density(&[x, y]);  // Local density
let g = field.green_function(&[x1, y1], &[x2, y2]);  // ⟨ψ†(r₁)ψ(r₂)⟩
let corr = field.density_correlation(&[x1, y1], &[x2, y2]);  // ⟨n(r₁)n(r₂)⟩
```

### `GeometryView`

Emergent geometry from entanglement.

```rust
use qspace_core::views::GeometryView;

let mut geom = GeometryView::new(5, 2)?;

// Compute geometry
let geometry = geom.compute_geometry();

// Access properties
let d = geometry.distances;  // Distance matrix
let dim = geometry.effective_dimension;  // Effective dimension
let curv = geometry.curvature;  // Curvature estimate
let emb = geometry.embedding;  // 3D coordinates
```

**Mathematical Background:**

Distance from mutual information:

d(A,B) = 1/(1 + I(A:B))

where I(A:B) = S(A) + S(B) - S(AB) is the mutual information.

---

## Backends Module

### `FockBackend`

Exact simulation in truncated Fock space.

```rust
use qspace_core::backends::FockBackend;

let backend = FockBackend::new(&qspace)?;
backend.initialize(&initial_state)?;
backend.step(dt)?;
let value = backend.observe(&observable)?;
```

### `SparseFockBackend`

Memory-optimized sparse matrix backend.

```rust
use qspace_core::backends::SparseFockBackend;

let backend = SparseFockBackend::new(&qspace)?;
// Same interface as FockBackend
```

### `KrylovPropagator`

Efficient time evolution using Lanczos algorithm.

```rust
use qspace_core::backends::KrylovPropagator;

let propagator = KrylovPropagator::new(30, 1e-10);  // max dim, tolerance
let psi_t = propagator.propagate_sparse(&h, &psi, dt)?;
```

**Mathematical Background:**

The Krylov method approximates exp(-iHt)|ψ⟩ by projecting onto the Krylov subspace:

K_m = span{|ψ⟩, H|ψ⟩, H²|ψ⟩, ..., H^{m-1}|ψ⟩}

This reduces complexity from O(N³) to O(N·m).

---

## Physics Module

### `QuantumMeasurement`

Projective and generalized measurements.

```rust
use qspace_core::physics::QuantumMeasurement;

let mut measurement = QuantumMeasurement::new();

// Projective measurement
let result = measurement.measure_mode(&rho, &dims, mode)?;
println!("Outcome: {}, Probability: {}", result.outcome, result.probability);

// POVM measurement
let result = measurement.measure_povm(&rho, &povm_elements)?;

// Weak measurement
let result = measurement.weak_measure(&rho, &dims, mode, strength)?;
```

---

## External Backends

### `IBMQuantumBackend`

Interface to IBM Quantum hardware.

```rust
use qspace_core::backends::IBMQuantumBackend;

let backend = IBMQuantumBackend::brisbane("your-token")?;

// Check capabilities
let caps = backend.capabilities();
println!("Qubits: {}", caps.num_qubits);
println!("T1: {:?} μs", caps.t1_us);

// Submit circuit
let job_id = backend.submit(&circuit, 1000)?;
let result = backend.get_results(&job_id, 300)?;
```

### `BraketBackend`

Interface to Amazon Braket.

```rust
use qspace_core::backends::BraketBackend;

let backend = BraketBackend::ionq_aria("us-east-1")?;
let backend = BraketBackend::sv1("us-east-1")?;  // Simulator
```

### `HybridExecutor`

Hybrid quantum-classical algorithms.

```rust
use qspace_core::backends::{HybridExecutor, VQE, QAOA};

// VQE
let vqe = VQE::new(4, AnsatzType::RealAmplitudes, 2);
let mut executor = HybridExecutor::with_ibm("simulator", "token", 1000)?;
let result = executor.optimize(&vqe.ansatz_circuit(), &hamiltonian, &params, 100)?;

// QAOA
let qaoa = QAOA::maxcut(&edges, 3);
let circuit = qaoa.circuit();
```

---

## Error Handling

All fallible operations return `Result<T, Error>`:

```rust
use qspace_core::error::{Error, Result};

match operation() {
    Ok(value) => println!("Success: {:?}", value),
    Err(Error::InvalidConfiguration(msg)) => eprintln!("Config error: {}", msg),
    Err(Error::DimensionMismatch { expected, got }) => {
        eprintln!("Dimension mismatch: expected {}, got {}", expected, got);
    }
    Err(e) => eprintln!("Other error: {}", e),
}
```

---

## Units and Conventions

QSpace uses natural units where ℏ = 1:

| Quantity | Unit | Conversion |
|----------|------|------------|
| Energy | GHz | 1 GHz = 4.136 μeV |
| Time | ns | 1 ns = 10⁻⁹ s |
| Frequency | GHz | 1 GHz = 10⁹ Hz |
| Temperature | GHz | T(K) = 20.84 × T(GHz) |

State vectors are normalized: ⟨ψ|ψ⟩ = 1
Density matrices are normalized: Tr(ρ) = 1
