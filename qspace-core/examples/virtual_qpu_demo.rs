//! Example: Virtual QPU Demo
//!
//! Demonstrates creating and using virtual QPUs that emulate
//! real quantum hardware (IBM, Google, IonQ).

use qspace_core::virtual_qpu::{VirtualQPU, QPUExecutor, Topology, NoiseModel};
use qspace_core::views::qubit::Gate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║         QSpace Virtual QPU Demonstration                  ║");
    println!("╚═══════════════════════════════════════════════════════════╝\n");

    // =========================================================================
    // 1. List Available Virtual QPUs
    // =========================================================================
    println!("=== Available Virtual QPUs ===\n");

    let qpus = vec![
        VirtualQPU::ibm_eagle(),
        VirtualQPU::ibm_heron(),
        VirtualQPU::google_sycamore(),
        VirtualQPU::ionq_forte(),
        VirtualQPU::ideal(20),
    ];

    for qpu in &qpus {
        println!("{}\n", qpu.info());
    }

    // =========================================================================
    // 2. Run on IBM Eagle (Virtual)
    // =========================================================================
    println!("\n=== Running on IBM Eagle (Virtual) ===\n");

    // Use smaller version for demo
    let ibm_qpu = VirtualQPU::new("IBM Eagle Mini", 5)
        .with_topology(Topology::Linear)
        .with_noise(NoiseModel::ibm_like(5));

    println!("{}\n", ibm_qpu.info());

    let mut exec = QPUExecutor::new(ibm_qpu)?;

    // Create GHZ state
    exec.apply(Gate::H, 0)?;
    exec.apply2(Gate::CNOT, 0, 1)?;
    exec.apply2(Gate::CNOT, 1, 2)?;
    exec.apply2(Gate::CNOT, 2, 3)?;
    exec.apply2(Gate::CNOT, 3, 4)?;

    println!("Circuit: H(0) → CNOT chain → GHZ state");
    println!("Elapsed time: {:.3} μs\n", exec.elapsed_time());

    // Run multiple shots
    let mut counts = std::collections::HashMap::new();
    for _ in 0..100 {
        exec.reset()?;
        exec.apply(Gate::H, 0)?;
        exec.apply2(Gate::CNOT, 0, 1)?;
        exec.apply2(Gate::CNOT, 1, 2)?;
        exec.apply2(Gate::CNOT, 2, 3)?;
        exec.apply2(Gate::CNOT, 3, 4)?;
        
        let result = exec.measure_all()?;
        let bitstring: String = result.iter().rev().map(|b| char::from(b'0' + b)).collect();
        *counts.entry(bitstring).or_insert(0) += 1;
    }

    println!("Results (100 shots):");
    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    for (bitstring, count) in sorted.iter().take(5) {
        println!("  |{}⟩: {} shots", bitstring, count);
    }

    // =========================================================================
    // 3. Run on Google Sycamore (Virtual)
    // =========================================================================
    println!("\n=== Running on Google Sycamore (Virtual) ===\n");

    let google_qpu = VirtualQPU::new("Sycamore Mini", 9)
        .with_topology(Topology::Grid { rows: 3, cols: 3 })
        .with_noise(NoiseModel::google_like(9));

    println!("{}\n", google_qpu.info());

    let mut exec = QPUExecutor::new(google_qpu)?;

    // Random circuit (simplified)
    for q in 0..9 {
        exec.apply(Gate::H, q)?;
    }
    // Apply CZ on grid edges
    exec.apply2(Gate::CZ, 0, 1)?;
    exec.apply2(Gate::CZ, 1, 2)?;
    exec.apply2(Gate::CZ, 3, 4)?;
    exec.apply2(Gate::CZ, 4, 5)?;
    exec.apply2(Gate::CZ, 6, 7)?;
    exec.apply2(Gate::CZ, 7, 8)?;

    println!("Circuit: H on all → CZ layer");
    println!("Elapsed time: {:.3} μs\n", exec.elapsed_time());

    let result = exec.measure_all()?;
    let bitstring: String = result.iter().rev().map(|b| char::from(b'0' + b)).collect();
    println!("Sample measurement: |{}⟩", bitstring);

    // =========================================================================
    // 4. Run on IonQ Forte (Virtual)
    // =========================================================================
    println!("\n=== Running on IonQ Forte (Virtual) ===\n");

    let ionq_qpu = VirtualQPU::ionq_forte();
    println!("IonQ has FULL connectivity - any qubit can interact with any other!\n");

    // Use smaller version
    let ionq_mini = VirtualQPU::new("IonQ Mini", 5)
        .with_topology(Topology::FullyConnected)
        .with_noise(NoiseModel::ionq_like(5));

    let mut exec = QPUExecutor::new(ionq_mini)?;

    // With full connectivity, we can do non-local gates directly
    exec.apply(Gate::H, 0)?;
    exec.apply2(Gate::CNOT, 0, 4)?;  // Direct connection 0-4!
    exec.apply2(Gate::CNOT, 0, 2)?;  // Direct connection 0-2!

    println!("Circuit: H(0) → CNOT(0,4) → CNOT(0,2)");
    println!("(No SWAP needed - full connectivity!)");
    println!("Elapsed time: {:.3} μs\n", exec.elapsed_time());

    let probs = exec.probabilities();
    println!("Top probabilities:");
    let mut indexed: Vec<_> = probs.iter().enumerate().collect();
    indexed.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap());
    for (idx, prob) in indexed.iter().take(4) {
        if **prob > 0.01 {
            println!("  |{:05b}⟩: {:.4}", idx, prob);
        }
    }

    // =========================================================================
    // 5. Custom QPU
    // =========================================================================
    println!("\n=== Creating Custom QPU ===\n");

    let custom_qpu = VirtualQPU::new("My Custom QPU", 6)
        .with_topology(Topology::Custom(vec![
            (0, 1), (1, 2), (2, 3),  // Linear part
            (3, 4), (4, 5),          // Continue
            (0, 5),                   // Close the ring
            (1, 4),                   // Cross connection
        ]))
        .with_noise(NoiseModel::uniform(6, 75.0, 50.0, 0.002, 0.015));

    println!("{}\n", custom_qpu.info());

    println!("Custom topology:");
    println!("  0 ─── 1 ─── 2 ─── 3");
    println!("  │     │           │");
    println!("  └─────┼───────────┤");
    println!("        │           │");
    println!("        4 ───────── 5");

    // =========================================================================
    // 6. Connectivity Check
    // =========================================================================
    println!("\n=== Connectivity Validation ===\n");

    let linear_qpu = VirtualQPU::new("Linear", 5).with_topology(Topology::Linear);
    let mut exec = QPUExecutor::new(linear_qpu)?;

    println!("Linear topology (0-1-2-3-4):");
    println!("  CNOT(0,1): {}", if exec.apply2(Gate::CNOT, 0, 1).is_ok() { "✓ OK" } else { "✗ FAIL" });
    exec.reset()?;
    println!("  CNOT(1,2): {}", if exec.apply2(Gate::CNOT, 1, 2).is_ok() { "✓ OK" } else { "✗ FAIL" });
    exec.reset()?;
    println!("  CNOT(0,2): {}", if exec.apply2(Gate::CNOT, 0, 2).is_ok() { "✓ OK" } else { "✗ NOT CONNECTED (need SWAP)" });
    exec.reset()?;
    println!("  CNOT(0,4): {}", if exec.apply2(Gate::CNOT, 0, 4).is_ok() { "✓ OK" } else { "✗ NOT CONNECTED (need routing)" });

    println!("\n═══════════════════════════════════════════════════════════");
    println!("Virtual QPU demonstration complete!");
    println!("═══════════════════════════════════════════════════════════");

    Ok(())
}
