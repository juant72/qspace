# QSpace Tutorials

This directory contains educational tutorials for learning QSpace, organized by topic and difficulty level.

## Tutorial Index

### Beginner

1. **[01_hello_quantum.rs](01_hello_quantum.rs)** - Your first quantum simulation
2. **[02_qubit_gates.rs](02_qubit_gates.rs)** - Basic qubit operations and gates
3. **[03_entanglement.rs](03_entanglement.rs)** - Creating and measuring entanglement

### Intermediate

4. **[04_jaynes_cummings.rs](04_jaynes_cummings.rs)** - Cavity QED simulation
5. **[05_open_systems.rs](05_open_systems.rs)** - Decoherence and Lindblad dynamics
6. **[06_continuous_variables.rs](06_continuous_variables.rs)** - Gaussian states and operations

### Advanced

7. **[07_tensor_networks.rs](07_tensor_networks.rs)** - MPS for large systems
8. **[08_vqe_h2.rs](08_vqe_h2.rs)** - Variational Quantum Eigensolver
9. **[09_emergent_geometry.rs](09_emergent_geometry.rs)** - Geometry from entanglement

## Running Tutorials

Each tutorial is a standalone Rust file that can be run with:

```bash
cd qspace
cargo run --example tutorial_name
```

Or compile and run directly:

```bash
rustc tutorial_name.rs -L target/release/deps -o tutorial
./tutorial
```

## Prerequisites

- Basic understanding of quantum mechanics
- Familiarity with Rust programming
- QSpace installed and built

## Learning Path

```
Beginner (1-3)
     │
     ▼
Intermediate (4-6)
     │
     ├──► Advanced Physics (7, 9)
     │
     └──► Quantum Computing (8)
```

## Additional Resources

- [QSpace Documentation](../../docs/)
- [API Reference](../../docs/API.md)
- [Theoretical Background](../../docs/THEORETICAL_LIMITS.md)
