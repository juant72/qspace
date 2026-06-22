//! QSpace CLI

use clap::Parser;
use std::path::PathBuf;
use std::fs;
use anyhow::{Result, Context};

#[derive(Parser)]
#[command(name = "qspace", version, about = "Quantum World Simulation Engine")]
enum Cli {
    /// Compile and analyze a QWDL file
    Compile {
        /// Input QWDL file
        input: PathBuf,
    },
    /// Run a simulation
    Run {
        /// Input QWDL file
        input: PathBuf,
        /// Backend to use (auto, fock, gaussian)
        #[arg(long, default_value = "auto")]
        backend: String,
    },
    /// Start visualization server
    Viz {
        /// Port to listen on
        #[arg(long, default_value = "8080")]
        port: u16,
    },
}

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    let cli = Cli::parse();

    match cli {
        Cli::Compile { input } => {
            compile_file(&input)?;
        }
        Cli::Run { input, backend } => {
            run_simulation(&input, &backend)?;
        }
        Cli::Viz { port } => {
            start_viz_server(port)?;
        }
    }
    
    Ok(())
}

fn compile_file(path: &PathBuf) -> Result<()> {
    println!("Compiling: {}", path.display());
    
    let source = fs::read_to_string(path)
        .context("Failed to read input file")?;
    
    let program = qspace_parser::parse(&source)
        .map_err(|e| anyhow::anyhow!("Parse error: {}", e))?;
    
    println!("✓ Parsed successfully");
    println!("  Found {} space(s)", program.spaces.len());
    
    let spaces = qspace_parser::ast_to_ir(&program)
        .map_err(|e| anyhow::anyhow!("Conversion error: {}", e))?;
    
    for space in &spaces {
        let analysis = space.analyze();
        println!("\nSpace: {}", space.name);
        println!("  Modes: {}", space.modes.len());
        for (name, dim) in &analysis.mode_dimensions {
            println!("    - {}: {} levels", name, dim);
        }
        println!("  Hilbert dimension: {}", analysis.total_dimension);
        println!("  Estimated memory: {:.2} KB", analysis.estimated_memory_bytes as f64 / 1024.0);
        println!("  Recommended backend: {:?}", analysis.recommended_backend);
        
        if !analysis.warnings.is_empty() {
            println!("  Warnings:");
            for w in &analysis.warnings {
                println!("    ⚠ {}", w);
            }
        }
    }
    
    println!("\n✓ Compilation successful");
    Ok(())
}

fn run_simulation(path: &PathBuf, backend_name: &str) -> Result<()> {
    println!("Running simulation: {}", path.display());
    
    let source = fs::read_to_string(path)
        .context("Failed to read input file")?;
    
    let program = qspace_parser::parse(&source)
        .map_err(|e| anyhow::anyhow!("Parse error: {}", e))?;
    
    let spaces = qspace_parser::ast_to_ir(&program)
        .map_err(|e| anyhow::anyhow!("Conversion error: {}", e))?;
    
    use qspace_core::backends::{BackendSelector, BackendType, SimulationBackend};
    
    for space in spaces {
        println!("\n=== Simulating: {} ===", space.name);
        
        // Parse backend type
        let backend_type: BackendType = backend_name.parse()
            .unwrap_or(BackendType::Auto);
        
        // Show recommendation
        if backend_type == BackendType::Auto {
            println!("{}", BackendSelector::explain(&space));
        }
        
        // Create backend using selector
        let mut backend = BackendSelector::create(&space, backend_type)
            .map_err(|e| anyhow::anyhow!("Backend error: {}", e))?;
        
        println!("Backend: {} (dim={})", backend.info().name, backend.info().dimension);
        
        // Initialize
        if let Some(initial) = &space.initial_state {
            backend.initialize(initial)
                .map_err(|e| anyhow::anyhow!("Init error: {}", e))?;
            println!("✓ Initialized");
        }
        
        // Get evolution parameters
        let (duration_ns, steps) = if let Some(evol) = &space.evolution {
            (evol.duration.as_nanos() as f64, evol.steps)
        } else {
            (100.0, 1000)
        };
        
        let dt = duration_ns * 1e-9 / steps as f64; // Convert to seconds
        
        println!("Evolving for {:.1} ns in {} steps (dt = {:.3} ns)", 
                 duration_ns, steps, dt * 1e9);
        
        // Progress bar
        let progress_interval = steps / 20;
        
        // Time evolution
        for step in 0..steps {
            backend.step(dt)
                .map_err(|e| anyhow::anyhow!("Step error: {}", e))?;
            
            if progress_interval > 0 && step % progress_interval == 0 {
                let pct = (step * 100) / steps;
                print!("\r[");
                for i in 0..20 {
                    if i * 5 < pct { print!("█"); } else { print!("░"); }
                }
                print!("] {}%", pct);
                use std::io::Write;
                std::io::stdout().flush().ok();
            }
        }
        println!("\r[████████████████████] 100%");
        
        // Measure observables
        println!("\nResults:");
        for obs in &space.observables {
            let value = backend.observe(obs)
                .map_err(|e| anyhow::anyhow!("Observe error: {}", e))?;
            
            match obs {
                qspace_core::ir::Observable::PhotonNumber { mode } => {
                    println!("  {}.photon_number = {:.4}", mode, value);
                }
                qspace_core::ir::Observable::Population { mode } => {
                    println!("  {}.population = {:.4}", mode, value);
                }
                qspace_core::ir::Observable::Purity => {
                    println!("  purity = {:.4}", value);
                }
                qspace_core::ir::Observable::Energy => {
                    println!("  energy = {:.4e} Hz", value);
                }
                _ => {
                    println!("  observable = {:.4}", value);
                }
            }
        }
        
        // Also show purity
        let purity = backend.observe(&qspace_core::ir::Observable::Purity)?;
        println!("  purity = {:.4}", purity);
    }
    
    println!("\n✓ Simulation complete");
    Ok(())
}

fn start_viz_server(port: u16) -> Result<()> {
    println!("Starting QSpace Visualization Server...");
    println!("Open http://localhost:{} in your browser", port);
    
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let server = qspace_viz::VizServer::new(port);
        server.run().await
    })?;
    
    Ok(())
}
