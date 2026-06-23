//! Example: Simple Research API for Scientists
//!
//! This shows the simplest way to use QARS for research.
//!
//! Run with: cargo run --example simple_research --release

use qspace_research::{
    AutonomousResearch, ResearchObjective,
    objective::ParameterType,
};

#[tokio::main]
async fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     QARS: Simple Research Example                                ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    // The simplest way to define a research objective
    let objective = ResearchObjective::simple(
        "Find Bell Violation",
        "chsh_parameter",
        "> 2.0"
    )
    .with_max_iterations(10)
    .with_hypothesis("Singlet state should violate Bell inequality")
    .with_parameter("circuit", ParameterType::Values {
        values: vec!["bell".into(), "singlet".into(), "ghz".into()],
    });

    // Run the research
    let research = AutonomousResearch::new(objective);
    let result = research.run().await;

    // Print summary
    println!("\n{}", result.summary());
}
