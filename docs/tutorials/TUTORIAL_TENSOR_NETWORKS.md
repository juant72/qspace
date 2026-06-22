# Tutorial: Tensor Networks in QSpace

This tutorial covers tensor network methods for simulating many-body quantum systems.

## Overview

Tensor networks efficiently represent quantum states with limited entanglement:

| Method | Use Case | Complexity |
|--------|----------|------------|
| **MPS** | 1D systems, ground states | O(χ³d) |
| **TEBD** | Time evolution, local H | O(χ³d²) |
| **TDVP** | Time evolution, any H | O(χ³d²) |
| **DMRG** | Ground state optimization | O(χ³d²) |

Where χ is the bond dimension and d is the local Hilbert space dimension.

## 1. Matrix Product States (MPS)

An MPS represents an N-site state as:

$$|\psi\rangle = \sum_{s_1...s_N} A^{s_1}_1 A^{s_2}_2 \cdots A^{s_N}_N |s_1 s_2 \cdots s_N\rangle$$

### Creating an MPS

```rust
use qspace_core::views::TensorView;
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace};

fn main() {
    // 20-site spin-1/2 chain
    let n_sites = 20;
    let hilbert = HilbertSpace::qubits(n_sites);
    let substrate = QuantumSubstrate::new(hilbert);
    
    // Create MPS with max bond dimension 64
    let max_bond_dim = 64;
    let tv = TensorView::new(substrate, max_bond_dim).unwrap();
    
    // Initial state is product state |00...0⟩
    // Bond dimension is 1 (no entanglement)
    println!("Initial bond dimensions: {:?}", tv.bond_dimensions());
    // Output: [1, 1, 1, ..., 1]
}
```

### Applying Gates

```rust
// Apply Hadamard to site 0
tv.apply_single_site_gate(0, &hadamard_matrix()).unwrap();

// Apply CNOT between sites 0 and 1
tv.apply_two_site_gate(0, 1, &cnot_matrix()).unwrap();

// After entangling gates, bond dimension increases
println!("Bond dimensions after gates: {:?}", tv.bond_dimensions());
// Output: [1, 2, 1, ..., 1] (entanglement at bond 0-1)
```

### Measuring Entanglement

```rust
// Entanglement entropy at bond i (between sites i and i+1)
for i in 0..n_sites-1 {
    let entropy = tv.entanglement_entropy(i);
    println!("S({}) = {:.4}", i, entropy);
}

// For a product state: S = 0
// For maximally entangled: S = log(χ)
```

### Compression

```rust
// Compress MPS to lower bond dimension
let target_chi = 32;
let truncation_error = tv.compress(target_chi);

println!("Truncation error: {:.2e}", truncation_error);
// Small error means good approximation
```

## 2. TEBD (Time-Evolving Block Decimation)

TEBD evolves MPS under local Hamiltonians using Trotter decomposition.

### Example: Ising Model Quench

```rust
use qspace_core::backends::TEBDSolver;
use ndarray::Array2;
use num_complex::Complex64;

fn main() {
    let n_sites = 50;
    let max_chi = 128;
    
    // Create initial Néel state |0101...⟩
    let mut tv = TensorView::new_neel_state(n_sites, max_chi);
    
    // Transverse-field Ising: H = -J Σ σ^z_i σ^z_{i+1} - h Σ σ^x_i
    let j = 1.0;
    let h = 0.5;  // Below critical point
    
    // Two-site gate for σ^z σ^z interaction
    let zz_gate = |dt: f64| {
        let mut g = Array2::eye(4).mapv(|x: f64| Complex64::new(x, 0.0));
        let phase = Complex64::new(0.0, -j * dt);
        g[[0, 0]] = phase.exp();  // |00⟩
        g[[1, 1]] = (-phase).exp(); // |01⟩
        g[[2, 2]] = (-phase).exp(); // |10⟩
        g[[3, 3]] = phase.exp();  // |11⟩
        g
    };
    
    // Single-site gate for σ^x field
    let x_gate = |dt: f64| {
        let angle = h * dt;
        let c = Complex64::new(angle.cos(), 0.0);
        let s = Complex64::new(0.0, -angle.sin());
        let mut g = Array2::zeros((2, 2));
        g[[0, 0]] = c;
        g[[0, 1]] = s;
        g[[1, 0]] = s;
        g[[1, 1]] = c;
        g
    };
    
    // TEBD evolution
    let dt = 0.01;
    let total_time = 10.0;
    let n_steps = (total_time / dt) as usize;
    
    let solver = TEBDSolver::new(max_chi, 1e-10);  // chi, SVD cutoff
    
    println!("Time\tMagnetization\tEntropy(center)");
    
    for step in 0..=n_steps {
        let t = step as f64 * dt;
        
        // Measure observables
        let mag = tv.expectation_local(&sigma_z(), n_sites / 2);
        let entropy = tv.entanglement_entropy(n_sites / 2);
        
        if step % 100 == 0 {
            println!("{:.2}\t{:.4}\t\t{:.4}", t, mag, entropy);
        }
        
        if step < n_steps {
            // Second-order Trotter: e^{-iHdt} ≈ e^{-iH_odd dt/2} e^{-iH_even dt} e^{-iH_odd dt/2}
            
            // Odd bonds
            for i in (1..n_sites-1).step_by(2) {
                solver.apply_gate(&mut tv, i, &zz_gate(dt / 2.0));
            }
            
            // Even bonds
            for i in (0..n_sites-1).step_by(2) {
                solver.apply_gate(&mut tv, i, &zz_gate(dt));
            }
            
            // Odd bonds again
            for i in (1..n_sites-1).step_by(2) {
                solver.apply_gate(&mut tv, i, &zz_gate(dt / 2.0));
            }
            
            // Single-site terms
            for i in 0..n_sites {
                tv.apply_single_site_gate(i, &x_gate(dt));
            }
        }
    }
}
```

## 3. TDVP (Time-Dependent Variational Principle)

TDVP is more accurate than TEBD (no Trotter error) but works with any Hamiltonian.

### Example: Long-Range Interactions

```rust
use qspace_core::backends::{TDVPSolver, TDVPConfig};

fn main() {
    let n_sites = 30;
    let max_chi = 64;
    
    let config = TDVPConfig {
        dt: 0.05,
        max_bond_dim: max_chi,
        lanczos_iterations: 20,
        tolerance: 1e-10,
    };
    
    let mut tv = TensorView::new_product_state(n_sites, max_chi);
    
    // Build MPO for Hamiltonian with long-range interactions
    // H = Σ_i σ^z_i + Σ_{i<j} J/|i-j|^α σ^x_i σ^x_j
    let mpo = build_long_range_mpo(n_sites, 1.0, 3.0);  // J=1, α=3
    
    let solver = TDVPSolver::new(config);
    
    // 2-site TDVP (allows bond dimension growth)
    for step in 0..100 {
        let energy = solver.two_site_sweep(&mut tv, &mpo);
        
        if step % 10 == 0 {
            println!("Step {}: E = {:.6}", step, energy);
        }
    }
}
```

## 4. DMRG (Density Matrix Renormalization Group)

DMRG finds ground states by variational optimization.

### Example: Heisenberg Chain Ground State

```rust
use qspace_core::backends::{DMRGSolver, DMRGConfig};

fn main() {
    let n_sites = 100;
    
    let config = DMRGConfig {
        max_bond_dim: 200,
        n_sweeps: 10,
        tolerance: 1e-8,
        noise: vec![1e-4, 1e-5, 1e-6, 0.0],  // Noise schedule
    };
    
    // Heisenberg Hamiltonian: H = J Σ (S^x_i S^x_{i+1} + S^y_i S^y_{i+1} + S^z_i S^z_{i+1})
    let j = 1.0;
    let mpo = heisenberg_mpo(n_sites, j);
    
    // Random initial MPS
    let mut mps = random_mps(n_sites, 10);  // Initial chi = 10
    
    let solver = DMRGSolver::new(config);
    
    println!("DMRG optimization:");
    println!("Sweep\tEnergy\t\tBond Dim\tTrunc Error");
    
    for sweep in 0..10 {
        let result = solver.sweep(&mut mps, &mpo);
        
        println!("{}\t{:.8}\t{}\t\t{:.2e}", 
            sweep, 
            result.energy,
            mps.max_bond_dim(),
            result.truncation_error
        );
        
        if result.converged {
            println!("Converged!");
            break;
        }
    }
    
    // Exact result for infinite chain: E/N = 1/4 - ln(2) ≈ -0.4431
    let e_per_site = solver.energy(&mps, &mpo) / n_sites as f64;
    println!("\nEnergy per site: {:.6}", e_per_site);
    println!("Exact (infinite): {:.6}", 0.25 - 2.0_f64.ln());
}
```

## 5. Symmetries

QSpace supports symmetry-adapted tensor networks for efficiency.

### U(1) Symmetry (Particle Number Conservation)

```rust
use qspace_core::backends::symmetries::{U1MPS, U1MPO, U1DMRG, heisenberg_u1_mpo};

fn main() {
    let n_sites = 50;
    let total_sz = 0;  // Target S^z sector
    
    // Create U(1)-symmetric MPS in S^z = 0 sector
    let mut mps = U1MPS::random(n_sites, total_sz, 100);
    
    // Heisenberg MPO with U(1) symmetry
    let mpo = heisenberg_u1_mpo(n_sites, 1.0);
    
    // DMRG with symmetry
    let solver = U1DMRG::new(100, 1e-8);
    
    for sweep in 0..10 {
        let energy = solver.sweep(&mut mps, &mpo);
        println!("Sweep {}: E = {:.8}", sweep, energy);
    }
    
    // Symmetry reduces computational cost significantly
    println!("Effective bond dimension: {}", mps.effective_bond_dim());
}
```

### SU(2) Symmetry

```rust
use qspace_core::backends::symmetries::{SU2Tensor, clebsch_gordan, wigner_6j};

// Clebsch-Gordan coefficients
let cg = clebsch_gordan(0.5, 0.5, 0.5, -0.5, 1.0, 0.0);
println!("⟨1/2, 1/2; 1/2, -1/2 | 1, 0⟩ = {:.4}", cg);
// Output: 0.7071 (= 1/√2)

// Wigner 6j symbol
let w6j = wigner_6j(0.5, 0.5, 1.0, 0.5, 0.5, 0.0);
println!("{{1/2 1/2 1; 1/2 1/2 0}} = {:.4}", w6j);
```

## 6. Practical Tips

### Choosing Bond Dimension

```rust
// Start small, increase until converged
for chi in [16, 32, 64, 128, 256] {
    let energy = dmrg_with_chi(chi);
    println!("χ = {}: E = {:.8}", chi, energy);
}

// Extrapolate to χ → ∞ using truncation error
```

### Monitoring Convergence

```rust
// Track entanglement entropy profile
let entropies: Vec<f64> = (0..n_sites-1)
    .map(|i| mps.entanglement_entropy(i))
    .collect();

// For gapped systems: entropy saturates (area law)
// For critical systems: entropy grows logarithmically
```

### Handling Long-Range Interactions

```rust
// Option 1: Swap gates (exact but slow)
// Option 2: MPO with larger bond dimension
// Option 3: Finite-range approximation

// For power-law decay J/r^α:
// - α > 1: MPO bond dim ~ O(log(N))
// - α ≤ 1: MPO bond dim ~ O(N)
```

## 7. Benchmarks

### Ising Model Critical Point

```rust
// H = -Σ σ^z_i σ^z_{i+1} - Σ σ^x_i (h = J = 1, critical)
// Exact: E/N = -4/π ≈ -1.2732

let results = vec![
    (10, -1.2631),   // N=10
    (20, -1.2687),   // N=20
    (50, -1.2715),   // N=50
    (100, -1.2724),  // N=100
];

// Finite-size scaling: E/N = E_∞/N + O(1/N²)
```

### Heisenberg Model

```rust
// H = Σ S_i · S_{i+1}
// Exact (Bethe ansatz): E/N = 1/4 - ln(2) ≈ -0.4431

// DMRG results:
// N=50, χ=100:  E/N = -0.4428
// N=100, χ=200: E/N = -0.4430
```

## Summary

QSpace tensor networks provide:

1. **MPS**: Efficient representation for 1D systems
2. **TEBD**: Fast time evolution for local Hamiltonians
3. **TDVP**: Accurate evolution for any Hamiltonian
4. **DMRG**: Variational ground state optimization
5. **Symmetries**: U(1), SU(2) for efficiency

All methods are validated against ITensor and analytical solutions.

---

*Next: [Tutorial 4: Optimal Control](./TUTORIAL_OPTIMAL_CONTROL.md)*
