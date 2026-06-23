//! Research session management

use crate::analyzer::{Analyzer, Analysis};
use crate::decision::{Decision, DecisionEngine, DecisionConfig};
use crate::executor::{QSpaceExecutor, ExperimentResult};
use crate::hypothesis::{Hypothesis, HypothesisGenerator, GridSearchGenerator};
use crate::objective::ResearchObjective;
use serde::{Deserialize, Serialize};

/// Configuration for a research session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    /// Maximum iterations
    pub max_iterations: usize,
    /// Number of shots per measurement
    pub shots: usize,
    /// Whether to use noise model
    pub use_noise: bool,
    /// Decision configuration
    pub decision: DecisionConfig,
    /// Output directory for results
    pub output_dir: Option<String>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            shots: 1000,
            use_noise: false,
            decision: DecisionConfig::default(),
            output_dir: None,
        }
    }
}

/// A research session
pub struct ResearchSession {
    id: String,
    objective: ResearchObjective,
    config: SessionConfig,
    generator: GridSearchGenerator,
    executor: QSpaceExecutor,
    analyzer: Analyzer,
    decision_engine: DecisionEngine,
    current_hypothesis: Option<Hypothesis>,
    history: Vec<ExperimentResult>,
    iteration: usize,
}

impl ResearchSession {
    pub fn new(objective: &ResearchObjective, config: &SessionConfig) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            objective: objective.clone(),
            config: config.clone(),
            generator: GridSearchGenerator::new(),
            executor: QSpaceExecutor::new()
                .with_shots(config.shots)
                .with_noise(config.use_noise),
            analyzer: Analyzer::new(objective.clone()),
            decision_engine: DecisionEngine::new(config.decision.clone()),
            current_hypothesis: None,
            history: Vec::new(),
            iteration: 0,
        }
    }
    
    /// Get session ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Get current iteration
    pub fn iteration(&self) -> usize {
        self.iteration
    }
    
    /// Generate next hypothesis
    pub fn generate_hypothesis(&mut self) -> Hypothesis {
        let hypothesis = if let Some(current) = &self.current_hypothesis {
            self.generator.next(&self.objective, &self.history, current)
        } else {
            self.generator.initial(&self.objective)
        };
        
        self.current_hypothesis = Some(hypothesis.clone());
        hypothesis
    }
    
    /// Generate Tayni code for current hypothesis
    pub fn generate_code(&self, hypothesis: &Hypothesis) -> String {
        self.generator.generate_code(hypothesis, &self.objective)
    }
    
    /// Execute code on QSpace
    pub fn execute(&mut self, code: &str) -> ExperimentResult {
        let hypothesis_id = self.current_hypothesis
            .as_ref()
            .map(|h| h.id.clone())
            .unwrap_or_else(|| "unknown".to_string());
        
        let result = self.executor.execute(code, &hypothesis_id);
        self.history.push(result.clone());
        result
    }
    
    /// Analyze results
    pub fn analyze(&mut self, result: &ExperimentResult) -> Analysis {
        self.analyzer.analyze(result)
    }
    
    /// Make decision about next step
    pub fn decide(&mut self, analysis: &Analysis) -> Decision {
        let hypothesis = self.current_hypothesis.as_ref().unwrap();
        let code = self.generator.generate_code(hypothesis, &self.objective);
        let result = self.history.last().unwrap();
        
        self.decision_engine.decide(
            &self.objective,
            hypothesis,
            &code,
            result,
            analysis,
            &self.history,
        )
    }
    
    /// Move to next iteration
    pub fn next_iteration(&mut self) {
        self.iteration += 1;
    }
    
    /// Get experiment history
    pub fn history(&self) -> &[ExperimentResult] {
        &self.history
    }
    
    /// Get best result so far
    pub fn best_result(&self) -> Option<&ExperimentResult> {
        self.analyzer.best_result()
    }
}
