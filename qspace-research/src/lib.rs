//! QSpace Autonomous Research System (QARS)
//!
//! A system for autonomous quantum experimentation where AI:
//! 1. Formulates hypotheses
//! 2. Generates Tayni code
//! 3. Executes on QSpace
//! 4. Analyzes results
//! 5. Iterates until solution found or search exhausted

pub mod objective;
pub mod hypothesis;
pub mod executor;
pub mod analyzer;
pub mod decision;
pub mod session;
pub mod report;
pub mod api;
pub mod llm;
pub mod qspace_executor;

pub use objective::{ResearchObjective, Target, Constraint, SearchParameter};
pub use hypothesis::{Hypothesis, HypothesisGenerator};
pub use executor::{QSpaceExecutor, ExperimentResult};
pub use analyzer::{Analyzer, Analysis, Metric};
pub use decision::{Decision, DecisionEngine};
pub use session::{ResearchSession, SessionConfig};
pub use report::{Report, ReportFormat};

/// Main entry point for autonomous research
pub struct AutonomousResearch {
    objective: ResearchObjective,
    config: SessionConfig,
}

impl AutonomousResearch {
    pub fn new(objective: ResearchObjective) -> Self {
        Self {
            objective,
            config: SessionConfig::default(),
        }
    }
    
    pub fn with_config(mut self, config: SessionConfig) -> Self {
        self.config = config;
        self
    }
    
    /// Run the autonomous research loop
    pub async fn run(&self) -> ResearchResult {
        let mut session = ResearchSession::new(&self.objective, &self.config);
        
        println!("╔══════════════════════════════════════════════════════════════════╗");
        println!("║     QARS: Autonomous Quantum Research Session                    ║");
        println!("║     Objective: {}",  format!("{:<43}║", &self.objective.name));
        println!("╚══════════════════════════════════════════════════════════════════╝\n");
        
        loop {
            let iteration = session.iteration();
            println!("[Iteration {}/{}]", iteration, self.config.max_iterations);
            
            // 1. Generate hypothesis
            let hypothesis = session.generate_hypothesis();
            println!("  Hypothesis: \"{}\"", hypothesis.description);
            
            // 2. Generate Tayni code
            let code = session.generate_code(&hypothesis);
            println!("  Generated Tayni code:");
            for line in code.lines().take(5) {
                println!("    {}", line);
            }
            if code.lines().count() > 5 {
                println!("    ...");
            }
            
            // 3. Execute on QSpace
            println!("\n  Executing on QSpace...");
            let result = session.execute(&code);
            
            // 4. Analyze results
            let analysis = session.analyze(&result);
            println!("  Result: {} = {:.4}", analysis.primary_metric.name, analysis.primary_metric.value);
            println!("\n  Analysis:");
            println!("    - Target: {} {}", self.objective.target.metric, self.objective.target.condition);
            println!("    - Current: {:.4}", analysis.primary_metric.value);
            println!("    - Status: {}", if analysis.target_met { "★★★ TARGET MET ★★★" } else { "NOT MET" });
            
            // 5. Decide next action
            let decision = session.decide(&analysis);
            
            match &decision {
                Decision::Continue { reason } => {
                    println!("\n  Decision: CONTINUE ({})\n", reason);
                }
                Decision::Success { solution } => {
                    println!("\n  Decision: SUCCESS\n");
                    return ResearchResult::Success {
                        session_id: session.id().to_string(),
                        iterations: iteration,
                        solution: solution.clone(),
                        history: session.history().to_vec(),
                    };
                }
                Decision::Exhausted { reason, best } => {
                    println!("\n  Decision: EXHAUSTED ({})\n", reason);
                    return ResearchResult::Exhausted {
                        session_id: session.id().to_string(),
                        iterations: iteration,
                        reason: reason.clone(),
                        best_result: best.clone(),
                        history: session.history().to_vec(),
                    };
                }
            }
            
            if iteration >= self.config.max_iterations {
                return ResearchResult::Exhausted {
                    session_id: session.id().to_string(),
                    iterations: iteration,
                    reason: "Maximum iterations reached".to_string(),
                    best_result: session.best_result().cloned(),
                    history: session.history().to_vec(),
                };
            }
            
            session.next_iteration();
        }
    }
}

/// Result of autonomous research
#[derive(Debug, Clone)]
pub enum ResearchResult {
    Success {
        session_id: String,
        iterations: usize,
        solution: Solution,
        history: Vec<ExperimentResult>,
    },
    Exhausted {
        session_id: String,
        iterations: usize,
        reason: String,
        best_result: Option<ExperimentResult>,
        history: Vec<ExperimentResult>,
    },
}

/// A solution that meets the research objective
#[derive(Debug, Clone)]
pub struct Solution {
    pub hypothesis: Hypothesis,
    pub code: String,
    pub result: ExperimentResult,
    pub analysis: Analysis,
}

impl ResearchResult {
    pub fn is_success(&self) -> bool {
        matches!(self, ResearchResult::Success { .. })
    }
    
    pub fn summary(&self) -> String {
        match self {
            ResearchResult::Success { iterations, solution, .. } => {
                format!(
                    "SUCCESS after {} iterations.\nSolution: {}\nMetric: {:.4}",
                    iterations,
                    solution.hypothesis.description,
                    solution.analysis.primary_metric.value
                )
            }
            ResearchResult::Exhausted { iterations, reason, best_result, .. } => {
                let best = best_result.as_ref()
                    .map(|r| format!("{:.4}", r.primary_value))
                    .unwrap_or_else(|| "N/A".to_string());
                format!(
                    "EXHAUSTED after {} iterations.\nReason: {}\nBest result: {}",
                    iterations, reason, best
                )
            }
        }
    }
}
