# QSpace: A Universal Quantum Substrate Simulator

[![License](https://img.shields.io/badge/License-MIT%2FApache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.75+-orange.svg)](https://www.rust-lang.org/)
[![Tests](https://img.shields.io/badge/Tests-91%20passing-green.svg)]()

**QSpace** is an open-source quantum simulation framework that provides a paradigm-agnostic substrate for quantum physics research. Unlike traditional quantum circuit simulators, QSpace models the underlying physical reality from which quantum phenomena emerge.

## Abstract

Classical quantum simulators typically impose a specific computational paradigm (gate-based, continuous-variable, or adiabatic) from the outset. QSpace takes a fundamentally different approach: it implements a **universal quantum substrate** that can be viewed through multiple interpretive lenses. This architecture enables:

1. **Paradigm-agnostic simulation**: The same physical system can be analyzed as qubits, continuous variables, tensor networks, or quantum fields
2. **Emergent properties**: Decoherence, entanglement geometry, and effective dimensions arise naturally from the physics
3. **Hardware abstraction**: Virtual quantum devices inherit realistic noise from the simulated environment

## Key Features

### Multi-Paradigm Views

| View | Description | Use Cases |
|------|-------------|-----------|
| `QubitView` | Discrete quantum computing | Gate-based algorithms, error correction |
| `CVView` | Continuous variables (Gaussian) | Photonic computing, quantum optics |
| `TensorView` | Matrix Product States | 1D systems, area-law states |
| `FieldView` | Lattice quantum fields | Condensed matter, QFT |
| `AnalogView` | Hamiltonian evolution | Quantum annealing, adiabatic QC |
| `GeometryView` | Emergent spacetime | Holography, quantum gravity |

### Simulation Backends

| Backend | Complexity | Best For |
|---------|------------|----------|
| `FockBackend` | O(N²) exact | Small systems (dim < 10⁴) |
| `SparseFockBackend` | O(nnz) | Sparse Hamiltonians |
| `GaussianBackend` | O(N²) | Gaussian states |
| `MPSBackend` | O(χ²dN) | 1D chains, low entanglement |
| `KrylovPropagator` | O(Nk) | Time evolution |

### External Hardware Integration

- **IBM Quantum**: Brisbane, Kyoto, Torino (127-133 qubits)
- **Amazon Braket**: IonQ, Rigetti, OQC, simulators
- **Hybrid Algorithms**: VQE, QAOA with classical optimization

## Installation

### From Source

```bash
git clone https://github.com/nelaia/qspace.git
cd qspace
cargo build --release
```

### Requirements

- Rust 1.75 or later
- LLVM/Clang (for some dependencies)

## Quick Start

### Example 1: Jaynes-Cummings Model

```rust
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace, HamiltonianBuilder};
use qspace_core::views::AnalogView;

// Create a cavity-atom system
let hilbert = HilbertSpace::new(&[15, 2]); // 15 Fock states, 2-level atom
let substrate = QuantumSubstrate::new(hilbert)
    .with_hamiltonian(HamiltonianBuilder::jaynes_cummings(
        5.0,   // cavity frequency (GHz)
        4.8,   // atom frequency (GHz)
        0.1,   // coupling strength (GHz)
    ));

// View as analog evolution
let mut analog = AnalogView::from_substrate(substrate)?;
analog.evolve_time(100.0)?; // 100 ns

// Measure observables
let photon_number = analog.expectation(Observable::PhotonNumber(0));
```

### Example 2: Bell State Preparation

```rust
use qspace_core::views::{QubitView, Gate};

let mut qubits = QubitView::new(2)?;

// Create Bell state |Φ+⟩ = (|00⟩ + |11⟩)/√2
qubits.apply(Gate::H, 0)?;
qubits.apply2(Gate::CNOT, 0, 1)?;

// Verify entanglement
let entropy = qubits.entanglement_entropy(0);
assert!((entropy - 1.0).abs() < 0.01); // Should be ~1 bit
```

### Example 3: VQE for H₂ Molecule

```rust
use qspace_core::backends::external::{HybridExecutor, VQE, PauliHamiltonian, AnsatzType};

// H2 Hamiltonian in minimal basis
let mut h2 = PauliHamiltonian::new();
h2.add_term(-1.0523, "II");
h2.add_term(0.3979, "IZ");
h2.add_term(-0.3979, "ZI");
h2.add_term(-0.0112, "ZZ");
h2.add_term(0.1809, "XX");

// Setup VQE
let vqe = VQE::new(2, AnsatzType::RealAmplitudes, 2);
let mut executor = HybridExecutor::with_ibm("ibmq_qasm_simulator", "token", 1000)?;

// Run optimization
let result = executor.optimize(
    &vqe.ansatz_circuit(),
    &h2,
    &vqe.initial_parameters(true),
    100,
)?;

println!("Ground state energy: {:.4} Ha", result.optimal_cost);
```

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                      USER APPLICATION                        │
└─────────────────────────────────────────────────────────────┘
                              │
┌─────────────────────────────────────────────────────────────┐
│                       VIEWS LAYER                            │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌───────┐ │
│  │ Qubit   │ │   CV    │ │ Tensor  │ │  Field  │ │Geometry│ │
│  │  View   │ │  View   │ │  View   │ │  View   │ │ View  │ │
│  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └───┬───┘ │
│       └───────────┴─────┬─────┴───────────┴──────────┘      │
└─────────────────────────┼───────────────────────────────────┘
                          │
┌─────────────────────────────────────────────────────────────┐
│                   QUANTUM SUBSTRATE                          │
│   ┌─────────────┐  ┌─────────────┐  ┌─────────────┐        │
│   │   Hilbert   │  │   State     │  │ Hamiltonian │        │
│   │   Space     │  │    ρ/|ψ⟩    │  │      H      │        │
│   └─────────────┘  └─────────────┘  └─────────────┘        │
│   ┌─────────────┐  ┌─────────────┐  ┌─────────────┐        │
│   │  Evolution  │  │Entanglement │  │  Geometry   │        │
│   │  (Lindblad) │  │  Structure  │  │  Emergent   │        │
│   └─────────────┘  └─────────────┘  └─────────────┘        │
└─────────────────────────┬───────────────────────────────────┘
                          │
┌─────────────────────────────────────────────────────────────┐
│                    BACKENDS LAYER                            │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐       │
│  │   Fock   │ │ Gaussian │ │   MPS    │ │ External │       │
│  │ (exact)  │ │  (CV)    │ │ (tensor) │ │(IBM/AWS) │       │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘       │
└─────────────────────────────────────────────────────────────┘
```

## Theoretical Foundation

### The Substrate Paradigm

QSpace is built on the principle that **qubits are not fundamental**—they are one possible interpretation of an underlying quantum reality. The substrate layer implements:

1. **Hilbert Space**: Abstract vector space without imposed structure
2. **State**: Pure (|ψ⟩) or mixed (ρ) quantum states
3. **Hamiltonian**: Generator of time evolution
4. **Evolution**: Schrödinger (closed) or Lindblad (open) dynamics
5. **Entanglement**: Non-classical correlations as fundamental property

### Emergent Geometry

Following ideas from holography (ER=EPR), QSpace can derive geometric properties from entanglement:

- **Distance**: d(A,B) ∝ 1/(1 + I(A:B)) where I is mutual information
- **Dimension**: Estimated from volume scaling with radius
- **Curvature**: Detected via triangle inequality violations

### Simulation Limits

| System Size | Exact (Fock) | MPS (χ=64) | Gaussian |
|-------------|--------------|------------|----------|
| 10 qubits   | ✓ (1024 dim) | ✓          | N/A      |
| 20 qubits   | ✗ (10⁶ dim)  | ✓          | N/A      |
| 50 qubits   | ✗            | ✓ (area-law)| N/A     |
| 10 modes    | ✓            | ✓          | ✓        |
| 100 modes   | ✗            | ✓          | ✓        |

## Validation

QSpace has been validated against analytical solutions for:

- **Rabi oscillations**: Period matches 2π/Ω within 1%
- **Jaynes-Cummings collapse/revival**: Correct revival time
- **Thermal equilibration**: Correct Boltzmann distribution
- **Decoherence rates**: T₁, T₂ match input parameters
- **Bell state entanglement**: Entropy = 1 bit exactly

See `tests/integration_tests.rs` for reproducible validation cases.

## Benchmarks

Performance on Intel i7-12700H (single thread):

| Operation | System Size | Time |
|-----------|-------------|------|
| State initialization | 2¹⁰ dim | 0.1 ms |
| Single RK4 step | 2¹⁰ dim | 2 ms |
| Full Lindblad evolution (1000 steps) | 2¹⁰ dim | 2 s |
| Entanglement entropy | 2¹⁰ dim | 5 ms |
| MPS contraction | 20 sites, χ=32 | 10 ms |

## Project Structure

```
qspace/
├── qspace-core/           # Core library
│   ├── src/
│   │   ├── substrate/     # Quantum substrate (Hilbert, State, Evolution)
│   │   ├── views/         # Paradigm views (Qubit, CV, Tensor, Field, Geometry)
│   │   ├── backends/      # Simulation backends (Fock, MPS, External)
│   │   ├── physics/       # Physical operations (Measurement)
│   │   └── devices/       # Hardware models (Transmon, Noise)
├── qspace-parser/         # QWDL language parser
├── qspace-cli/            # Command-line interface
├── qspace-viz/            # Visualization server
├── qspace-tayni/          # TAYNI quantum language integration
├── docs/                  # Documentation
│   ├── ARCHITECTURE.md
│   ├── QWDL-SPEC.md
│   ├── QSPACE_V2_VISION.md
│   └── THEORETICAL_LIMITS.md
└── examples/              # Example simulations
```

## QWDL: Quantum World Description Language

QSpace includes a domain-specific language for declarative quantum system specification:

```qwdl
space transmon_cavity {
    mode cavity: bosonic(cutoff: 20) {
        frequency: 7.5 GHz
    }
    
    mode qubit: spin(1/2) {
        frequency: 5.2 GHz
    }
    
    coupling jaynes_cummings(cavity, qubit) {
        strength: 150 MHz
    }
    
    environment {
        cavity -> thermal(n_th: 0.01, kappa: 0.5 MHz)
        qubit -> decay(gamma: 0.01 MHz)
    }
    
    initial {
        cavity: vacuum
        qubit: ground
    }
    
    evolve {
        method: lindblad
        duration: 1 us
        dt: 1 ns
    }
    
    observe {
        cavity.photon_number
        qubit.population
        entanglement(cavity, qubit)
    }
}
```

## Contributing

We welcome contributions from the quantum computing and physics communities. Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Areas of Interest

- Additional physics models (spin chains, lattice gauge theories)
- GPU acceleration (CUDA/ROCm backends)
- Integration with other quantum frameworks (Qiskit, Cirq, PennyLane)
- Visualization and analysis tools
- Educational materials and tutorials

## Citation

If you use QSpace in your research, please cite:

```bibtex
@software{qspace2026,
  title = {QSpace: A Universal Quantum Substrate Simulator},
  author = {TAYNI/Nelaia Team},
  year = {2026},
  url = {https://github.com/nelaia/qspace},
  version = {0.1.0}
}
```

## Related Work

QSpace draws inspiration from and complements:

- **QuTiP** (Python): Open quantum systems dynamics
- **ITensor** (C++/Julia): Tensor network methods
- **Strawberry Fields** (Python): Continuous-variable quantum computing
- **Qiskit** (Python): Gate-based quantum computing
- **PennyLane** (Python): Differentiable quantum computing

## License

QSpace is dual-licensed under MIT and Apache 2.0. You may choose either license.

## Acknowledgments

This project was developed as part of the TAYNI quantum computing initiative at Nelaia.

---

**Contact**: For academic collaborations, please open an issue or contact the maintainers.
