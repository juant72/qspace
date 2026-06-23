//! Example: Autonomous Bell Violation Research
//!
//! This example demonstrates how scientists can use QARS to
//! automatically search for conditions that produce Bell violation.
//!
//! Run with: cargo run --example bell_research --release

use qspace_research::{
    AutonomousResearch, ResearchObjective, SessionConfig,
    objective::{Target, Constraints, SearchParameter, ParameterType},
    report::{Report, ReportFormat},
};

#[tokio::main]
async fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     QARS Example: Autonomous Bell Violation Research             ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    // Define the research objective
    let objective = ResearchObjective {
        name: "Bell Violation from Quantum States".to_string(),
        description: "Find quantum circuit configurations that violate Bell inequality (S > 2)".to_string(),
        target: Target {
            metric: "chsh_parameter".to_string(),
            condition: "> 2.0".to_string(),
            ideal: Some(2.828),
        },
        constraints: Constraints {
            max_iterations: 20,
            max_qubits: 4,
            timeout_seconds: 30,
            max_total_time: Some(300),
        },
        search_space: vec![
            SearchParameter {
                name: "circuit_type".to_string(),
                param_type: ParameterType::Values {
                    values: vec![
                        "bell".to_string(),
                        "ghz".to_string(),
                        "singlet".to_string(),
                        "random".to_string(),
                    ],
                },
            },
            SearchParameter {
                name: "n_qubits".to_string(),
                param_type: ParameterType::IntRange {
                    int_range: (2, 4),
                },
            },
        ],
        initial_hypothesis: Some(
            "Standard Bell state (H + CNOT) should approach but may not exceed S=2. \
             Singlet state should achieve maximum violation S=2√2.".to_string()
        ),
    };

    // Configure the session
    let config = SessionConfig {
        max_iterations: 20,
        shots: 1000,
        use_noise: false,
        ..Default::default()
    };

    // Create and run autonomous research
    let research = AutonomousResearch::new(objective.clone())
        .with_config(config);

    println!("Starting autonomous research...\n");
    println!("Objective: {}", objective.name);
    println!("Target: {} {}", objective.target.metric, objective.target.condition);
    println!("Max iterations: {}\n", objective.constraints.max_iterations);

    let result = research.run().await;

    // Generate and display report
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("RESEARCH COMPLETE");
    println!("═══════════════════════════════════════════════════════════════════\n");

    let report = Report::from_result(&result, &objective.name);
    println!("{}", report.render(ReportFormat::Text));

    // Also save as JSON
    let json_report = report.render(ReportFormat::Json);
    println!("\nJSON Report saved to: bell_research_result.json");
    std::fs::write("bell_research_result.json", json_report).ok();

    // Summary
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("SUMMARY FOR SCIENTISTS");
    println!("═══════════════════════════════════════════════════════════════════\n");

    println!("{}", result.summary());

    if result.is_success() {
        println!("\n✓ The research found a configuration that violates Bell inequality!");
        println!("  This confirms that QSpace correctly simulates quantum mechanics.");
    } else {
        println!("\n○ The research did not find Bell violation in the search space.");
        println!("  Consider expanding the search parameters or trying different approaches.");
    }
}
