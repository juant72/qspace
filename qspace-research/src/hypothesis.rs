//! Hypothesis generation and management

use serde::{Deserialize, Serialize};
use crate::objective::ResearchObjective;
use crate::executor::ExperimentResult;

/// A hypothesis to test
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    /// Unique identifier
    pub id: String,
    /// Human-readable description
    pub description: String,
    /// Parameters to use
    pub parameters: Vec<(String, ParameterValue)>,
    /// Rationale for this hypothesis
    pub rationale: String,
    /// Parent hypothesis (if refined from another)
    pub parent_id: Option<String>,
}

/// Value of a parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParameterValue {
    Float(f64),
    Int(i64),
    String(String),
    Bool(bool),
}

impl std::fmt::Display for ParameterValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParameterValue::Float(v) => write!(f, "{}", v),
            ParameterValue::Int(v) => write!(f, "{}", v),
            ParameterValue::String(v) => write!(f, "{}", v),
            ParameterValue::Bool(v) => write!(f, "{}", v),
        }
    }
}

/// Trait for hypothesis generators
pub trait HypothesisGenerator {
    /// Generate initial hypothesis
    fn initial(&self, objective: &ResearchObjective) -> Hypothesis;
    
    /// Generate next hypothesis based on history
    fn next(
        &mut self,
        objective: &ResearchObjective,
        history: &[ExperimentResult],
        current: &Hypothesis,
    ) -> Hypothesis;
    
    /// Generate Tayni code for a hypothesis
    fn generate_code(&self, hypothesis: &Hypothesis, objective: &ResearchObjective) -> String;
}

/// Simple grid search hypothesis generator
pub struct GridSearchGenerator {
    current_index: usize,
}

impl GridSearchGenerator {
    pub fn new() -> Self {
        Self {
            current_index: 0,
        }
    }
}

impl Default for GridSearchGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl HypothesisGenerator for GridSearchGenerator {
    fn initial(&self, objective: &ResearchObjective) -> Hypothesis {
        let description = objective.initial_hypothesis
            .clone()
            .unwrap_or_else(|| format!("Initial exploration for {}", objective.name));
        
        Hypothesis {
            id: uuid::Uuid::new_v4().to_string(),
            description,
            parameters: Vec::new(),
            rationale: "Starting point for grid search".to_string(),
            parent_id: None,
        }
    }
    
    fn next(
        &mut self,
        objective: &ResearchObjective,
        _history: &[ExperimentResult],
        current: &Hypothesis,
    ) -> Hypothesis {
        self.current_index += 1;
        let index = self.current_index;
        
        // Simple: vary parameters systematically
        let mut params = Vec::new();
        
        for (i, param) in objective.search_space.iter().enumerate() {
            let value = match &param.param_type {
                crate::objective::ParameterType::Range { range, scale } => {
                    let steps = 10;
                    let step = index % steps;
                    let t = step as f64 / (steps - 1) as f64;
                    
                    let value = if scale.as_deref() == Some("log") {
                        let log_min = range.0.ln();
                        let log_max = range.1.ln();
                        (log_min + t * (log_max - log_min)).exp()
                    } else {
                        range.0 + t * (range.1 - range.0)
                    };
                    
                    ParameterValue::Float(value)
                }
                crate::objective::ParameterType::Values { values } => {
                    let idx = (index / (i + 1)) % values.len();
                    ParameterValue::String(values[idx].clone())
                }
                crate::objective::ParameterType::IntRange { int_range } => {
                    let range_size = (int_range.1 - int_range.0) as usize;
                    let value = int_range.0 + ((index % range_size.max(1)) as i64);
                    ParameterValue::Int(value)
                }
            };
            
            params.push((param.name.clone(), value));
        }
        
        let description = if params.is_empty() {
            format!("Iteration {} exploration", index)
        } else {
            let param_str: Vec<String> = params.iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect();
            format!("Testing: {}", param_str.join(", "))
        };
        
        Hypothesis {
            id: uuid::Uuid::new_v4().to_string(),
            description,
            parameters: params,
            rationale: format!("Grid search iteration {}", index),
            parent_id: Some(current.id.clone()),
        }
    }
    
    fn generate_code(&self, hypothesis: &Hypothesis, objective: &ResearchObjective) -> String {
        // Generate Tayni code based on the objective and hypothesis
        let metric = &objective.target.metric;
        
        let params_code: Vec<String> = hypothesis.parameters.iter()
            .map(|(k, v)| format!("    let {} = {};", k, v))
            .collect();
        
        let params_section = if params_code.is_empty() {
            "    // Default parameters".to_string()
        } else {
            params_code.join("\n")
        };
        
        format!(r#"// Auto-generated Tayni code for: {}
// Hypothesis: {}

quantum experiment() {{
{}
    
    // Create quantum system
    let n_qubits = 2;
    let q = qubit::create(n_qubits);
    
    // Prepare state based on hypothesis
    q.h(0);
    q.cnot(0, 1);
    
    // Measure target metric: {}
    let result = q.measure_{}();
    
    return result;
}}
"#, 
            objective.name,
            hypothesis.description,
            params_section,
            metric,
            metric.replace("_", "")
        )
    }
}

/// LLM-based hypothesis generator (placeholder for API integration)
pub struct LLMGenerator {
    api_key: Option<String>,
    model: String,
}

impl LLMGenerator {
    pub fn new(model: &str) -> Self {
        Self {
            api_key: std::env::var("OPENAI_API_KEY").ok(),
            model: model.to_string(),
        }
    }
    
    pub fn with_api_key(mut self, key: &str) -> Self {
        self.api_key = Some(key.to_string());
        self
    }
}

impl HypothesisGenerator for LLMGenerator {
    fn initial(&self, objective: &ResearchObjective) -> Hypothesis {
        // In real implementation, this would call the LLM API
        // For now, fall back to simple generation
        let grid = GridSearchGenerator::new();
        grid.initial(objective)
    }
    
    fn next(
        &mut self,
        objective: &ResearchObjective,
        history: &[ExperimentResult],
        current: &Hypothesis,
    ) -> Hypothesis {
        // In real implementation, this would:
        // 1. Format history as context
        // 2. Ask LLM to suggest next hypothesis
        // 3. Parse response
        
        // For now, fall back to grid search
        let mut grid = GridSearchGenerator::new();
        grid.next(objective, history, current)
    }
    
    fn generate_code(&self, hypothesis: &Hypothesis, objective: &ResearchObjective) -> String {
        // In real implementation, LLM would generate the code
        let grid = GridSearchGenerator::new();
        grid.generate_code(hypothesis, objective)
    }
}
