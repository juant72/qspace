//! Decision engine for research continuation

use serde::{Deserialize, Serialize};
use crate::analyzer::{Analysis, Trend};
use crate::executor::ExperimentResult;
use crate::hypothesis::Hypothesis;
use crate::objective::ResearchObjective;
use crate::Solution;

/// Decision about whether to continue research
#[derive(Debug, Clone)]
pub enum Decision {
    /// Continue with next hypothesis
    Continue {
        reason: String,
    },
    /// Success - target achieved
    Success {
        solution: Solution,
    },
    /// Search exhausted without finding solution
    Exhausted {
        reason: String,
        best: Option<ExperimentResult>,
    },
}

/// Configuration for decision making
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecisionConfig {
    /// Minimum improvement to continue (relative)
    pub min_improvement: f64,
    /// Number of iterations without improvement before stopping
    pub patience: usize,
    /// Whether to stop on first success
    pub stop_on_success: bool,
}

impl Default for DecisionConfig {
    fn default() -> Self {
        Self {
            min_improvement: 0.001,
            patience: 10,
            stop_on_success: true,
        }
    }
}

/// Engine for making research decisions
pub struct DecisionEngine {
    config: DecisionConfig,
    iterations_without_improvement: usize,
    best_value: f64,
}

impl DecisionEngine {
    pub fn new(config: DecisionConfig) -> Self {
        Self {
            config,
            iterations_without_improvement: 0,
            best_value: f64::NEG_INFINITY,
        }
    }
    
    /// Make a decision based on analysis
    pub fn decide(
        &mut self,
        objective: &ResearchObjective,
        hypothesis: &Hypothesis,
        code: &str,
        result: &ExperimentResult,
        analysis: &Analysis,
        history: &[ExperimentResult],
    ) -> Decision {
        // Check if target met
        if analysis.target_met && self.config.stop_on_success {
            return Decision::Success {
                solution: Solution {
                    hypothesis: hypothesis.clone(),
                    code: code.to_string(),
                    result: result.clone(),
                    analysis: analysis.clone(),
                },
            };
        }
        
        // Track improvement
        let current_value = analysis.primary_metric.value;
        let is_maximizing = objective.target.condition.starts_with('>');
        
        let improved = if is_maximizing {
            current_value > self.best_value + self.config.min_improvement
        } else {
            current_value < self.best_value - self.config.min_improvement
        };
        
        if improved {
            self.best_value = current_value;
            self.iterations_without_improvement = 0;
        } else {
            self.iterations_without_improvement += 1;
        }
        
        // Check if we should stop due to lack of progress
        if self.iterations_without_improvement >= self.config.patience {
            let best = history.iter()
                .max_by(|a, b| {
                    let va = a.primary_value;
                    let vb = b.primary_value;
                    if is_maximizing {
                        va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                    } else {
                        vb.partial_cmp(&va).unwrap_or(std::cmp::Ordering::Equal)
                    }
                })
                .cloned();
            
            return Decision::Exhausted {
                reason: format!(
                    "No improvement for {} iterations (best: {:.4})",
                    self.config.patience,
                    self.best_value
                ),
                best,
            };
        }
        
        // Check trend
        let reason = match analysis.improvement {
            Some(imp) if imp > 0.0 => format!("improving (+{:.4})", imp),
            Some(imp) if imp < 0.0 => format!("exploring (changed by {:.4})", imp),
            _ => "exploring parameter space".to_string(),
        };
        
        Decision::Continue { reason }
    }
    
    /// Reset the engine state
    pub fn reset(&mut self) {
        self.iterations_without_improvement = 0;
        self.best_value = f64::NEG_INFINITY;
    }
}

impl Default for DecisionEngine {
    fn default() -> Self {
        Self::new(DecisionConfig::default())
    }
}
