//! QSpace CLI - Main entry point
//!
//! Run with: cargo run --bin qspace-cli -- --qubits 5

use qspace_core::cli::run_interactive;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let mut n_qubits = 3;  // Default
    
    // Parse arguments
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--qubits" | "-q" => {
                if i + 1 < args.len() {
                    n_qubits = args[i + 1].parse().unwrap_or(3);
                    i += 1;
                }
            }
            "--help" | "-h" => {
                println!("QSpace CLI - Quantum Simulation Environment");
                println!();
                println!("Usage: qspace-cli [OPTIONS]");
                println!();
                println!("Options:");
                println!("  -q, --qubits <N>  Number of qubits (default: 3)");
                println!("  -h, --help        Show this help");
                println!();
                println!("Example:");
                println!("  qspace-cli --qubits 5");
                return;
            }
            _ => {}
        }
        i += 1;
    }
    
    // Limit for practical simulation
    if n_qubits > 20 {
        eprintln!("Warning: {} qubits requires {} states. Limiting to 20.", 
            n_qubits, 1u64 << n_qubits);
        n_qubits = 20;
    }
    
    run_interactive(n_qubits);
}
