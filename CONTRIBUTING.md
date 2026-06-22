# Contributing to QSpace

Thank you for your interest in contributing to QSpace! This document provides guidelines for contributing to the project.

## Code of Conduct

We are committed to providing a welcoming and inclusive environment. All contributors are expected to:

- Be respectful and constructive in discussions
- Focus on technical merit and scientific accuracy
- Acknowledge the contributions of others
- Follow academic integrity standards

## How to Contribute

### Reporting Issues

Before creating an issue, please:

1. Search existing issues to avoid duplicates
2. Use the appropriate issue template
3. Provide minimal reproducible examples when reporting bugs
4. Include system information (OS, Rust version, hardware)

### Types of Contributions

#### 1. Bug Fixes

- Create an issue describing the bug
- Reference the issue in your pull request
- Include tests that reproduce the bug
- Ensure all existing tests pass

#### 2. New Features

For significant features, please:

1. Open a discussion or issue first
2. Describe the use case and proposed implementation
3. Wait for feedback before starting implementation
4. Follow the existing code architecture

#### 3. Documentation

- Fix typos and improve clarity
- Add examples and tutorials
- Improve API documentation
- Translate documentation

#### 4. Physics Models

When adding new physics models:

- Provide references to the underlying theory
- Include validation against analytical solutions or literature
- Document assumptions and limitations
- Add appropriate tests

### Development Setup

```bash
# Clone the repository
git clone https://github.com/nelaia/qspace.git
cd qspace

# Build in debug mode
cargo build

# Run tests
cargo test

# Run with optimizations
cargo build --release
```

### Code Style

- Follow Rust standard formatting (`cargo fmt`)
- Use `cargo clippy` for linting
- Write documentation for public APIs
- Use meaningful variable and function names
- Prefer clarity over cleverness

### Commit Messages

Follow conventional commits:

```
type(scope): description

[optional body]

[optional footer]
```

Types: `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `chore`

Examples:
```
feat(views): add CVView for continuous variable systems
fix(fock): correct normalization in thermal state initialization
docs(readme): add citation information
test(substrate): add Bell state entanglement validation
```

### Pull Request Process

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Make your changes
4. Run tests (`cargo test`)
5. Run formatting (`cargo fmt`)
6. Run linting (`cargo clippy`)
7. Commit your changes
8. Push to your fork
9. Create a pull request

### Review Process

- All PRs require at least one review
- CI must pass (tests, formatting, linting)
- Documentation must be updated if needed
- Breaking changes require discussion

## Scientific Standards

### Validation Requirements

New physics implementations must include:

1. **Analytical validation**: Compare against known solutions
2. **Literature references**: Cite relevant papers
3. **Numerical accuracy**: Document precision and limitations
4. **Edge cases**: Test boundary conditions

### Documentation Standards

Physics documentation should include:

- Mathematical formulation (LaTeX in doc comments)
- Physical interpretation
- Assumptions and approximations
- References to literature

Example:
```rust
/// Jaynes-Cummings Hamiltonian
/// 
/// Implements the interaction between a two-level atom and a single
/// cavity mode in the rotating wave approximation:
/// 
/// H = ℏω_c a†a + ℏω_a σ_z/2 + ℏg(a†σ_- + aσ_+)
/// 
/// # References
/// 
/// - Jaynes, E. T., & Cummings, F. W. (1963). Comparison of quantum and 
///   semiclassical radiation theories with application to the beam maser.
///   Proceedings of the IEEE, 51(1), 89-109.
/// 
/// # Parameters
/// 
/// * `omega_c` - Cavity frequency (rad/s)
/// * `omega_a` - Atom transition frequency (rad/s)  
/// * `g` - Coupling strength (rad/s)
```

## Areas Seeking Contributions

### High Priority

- [ ] GPU acceleration (CUDA backend)
- [ ] Additional noise models (1/f noise, crosstalk)
- [ ] Quantum error correction codes
- [ ] Integration with Qiskit/Cirq

### Medium Priority

- [ ] Visualization improvements
- [ ] Performance benchmarks
- [ ] Educational tutorials
- [ ] Additional hardware models

### Research Directions

- [ ] Tensor network improvements (MERA, PEPS)
- [ ] Variational algorithms (VQE variants)
- [ ] Quantum machine learning integration
- [ ] Open quantum systems (non-Markovian)

## Getting Help

- **Issues**: For bugs and feature requests
- **Discussions**: For questions and ideas
- **Email**: For private inquiries

## License

By contributing, you agree that your contributions will be licensed under the same terms as the project (MIT OR Apache-2.0).

## Acknowledgment

Contributors will be acknowledged in:
- The CONTRIBUTORS file
- Release notes for significant contributions
- Academic publications when appropriate

Thank you for helping make QSpace better!
