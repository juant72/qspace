//! REST API for QARS
//! 
//! Provides HTTP endpoints for:
//! - Submitting research requests (natural language or structured)
//! - Monitoring research progress
//! - Retrieving results

use serde::{Deserialize, Serialize};
use crate::{ResearchObjective, Target, Constraint, SearchParameter, objective::{Constraints, ParameterType}};

/// API request for starting research
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchRequest {
    /// Natural language query (will be interpreted by LLM)
    #[serde(default)]
    pub query: Option<String>,
    
    /// Structured objective (alternative to query)
    #[serde(default)]
    pub objective: Option<ResearchObjective>,
    
    /// Configuration overrides
    #[serde(default)]
    pub config: RequestConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RequestConfig {
    /// Maximum iterations (default: 20)
    #[serde(default)]
    pub max_iterations: Option<usize>,
    
    /// Timeout in seconds (default: 300)
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
    
    /// Stream progress updates
    #[serde(default)]
    pub stream: bool,
}

/// API response for research status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchStatus {
    pub session_id: String,
    pub status: SessionStatus,
    pub progress: Progress,
    pub current_best: Option<BestResult>,
    pub messages: Vec<StatusMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionStatus {
    Pending,
    Running,
    Success,
    Exhausted,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Progress {
    pub iteration: usize,
    pub max_iterations: usize,
    pub percent: f64,
    pub elapsed_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BestResult {
    pub metric_name: String,
    pub metric_value: f64,
    pub hypothesis: String,
    pub code_snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusMessage {
    pub timestamp: String,
    pub level: MessageLevel,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageLevel {
    Info,
    Progress,
    Result,
    Warning,
    Error,
}

/// Final research response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchResponse {
    pub session_id: String,
    pub success: bool,
    pub summary: String,
    pub result: Option<SuccessResult>,
    pub best_attempt: Option<BestResult>,
    pub total_iterations: usize,
    pub elapsed_seconds: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessResult {
    pub hypothesis: String,
    pub code: String,
    pub metric_name: String,
    pub metric_value: f64,
    pub interpretation: String,
}

/// Interpret natural language query into structured objective
pub fn interpret_query(query: &str) -> InterpretedQuery {
    let query_lower = query.to_lowercase();
    
    // Detect intent
    let intent = if query_lower.contains("bell") || query_lower.contains("chsh") || query_lower.contains("entangle") {
        QueryIntent::BellViolation
    } else if query_lower.contains("vqe") || query_lower.contains("ground state") || query_lower.contains("energy") {
        QueryIntent::GroundStateEnergy
    } else if query_lower.contains("qaoa") || query_lower.contains("maxcut") || query_lower.contains("optim") {
        QueryIntent::Optimization
    } else if query_lower.contains("grover") || query_lower.contains("search") || query_lower.contains("find") {
        QueryIntent::Search
    } else if query_lower.contains("teleport") {
        QueryIntent::Teleportation
    } else if query_lower.contains("error") || query_lower.contains("correct") || query_lower.contains("noise") {
        QueryIntent::ErrorCorrection
    } else {
        QueryIntent::General
    };
    
    // Extract parameters
    let num_qubits = extract_number(&query_lower, &["qubit", "qubits"]).unwrap_or(2);
    
    // Build objective based on intent
    let objective = match intent {
        QueryIntent::BellViolation => ResearchObjective {
            name: "Bell Violation Search".to_string(),
            description: format!("Find configuration that violates Bell inequality: {}", query),
            target: Target {
                metric: "chsh".to_string(),
                condition: "> 2.0".to_string(),
                ideal: Some(2.828),
            },
            constraints: Constraints {
                max_iterations: 20,
                max_qubits: num_qubits,
                timeout_seconds: 60,
                max_total_time: None,
            },
            search_space: vec![
                SearchParameter {
                    name: "state_type".to_string(),
                    param_type: ParameterType::Values {
                        values: vec!["singlet".to_string(), "triplet".to_string(), "bell_phi".to_string()],
                    },
                },
                SearchParameter {
                    name: "measurement_basis".to_string(),
                    param_type: ParameterType::Values {
                        values: vec!["optimal".to_string(), "standard".to_string()],
                    },
                },
            ],
            initial_hypothesis: Some("Singlet state with optimal measurement angles".to_string()),
        },
        QueryIntent::GroundStateEnergy => ResearchObjective {
            name: "Ground State Energy".to_string(),
            description: format!("Find ground state energy: {}", query),
            target: Target {
                metric: "energy".to_string(),
                condition: "< -1.0".to_string(),
                ideal: Some(-1.137),
            },
            constraints: Constraints {
                max_iterations: 30,
                max_qubits: num_qubits,
                timeout_seconds: 120,
                max_total_time: None,
            },
            search_space: vec![
                SearchParameter {
                    name: "ansatz".to_string(),
                    param_type: ParameterType::Values {
                        values: vec!["hardware_efficient".to_string(), "uccsd".to_string()],
                    },
                },
                SearchParameter {
                    name: "depth".to_string(),
                    param_type: ParameterType::IntRange {
                        int_range: (1, 4),
                    },
                },
            ],
            initial_hypothesis: Some("Hardware-efficient ansatz with depth 2".to_string()),
        },
        QueryIntent::Optimization => ResearchObjective {
            name: "QAOA Optimization".to_string(),
            description: format!("Optimize using QAOA: {}", query),
            target: Target {
                metric: "approximation_ratio".to_string(),
                condition: "> 0.9".to_string(),
                ideal: Some(1.0),
            },
            constraints: Constraints::default(),
            search_space: vec![
                SearchParameter {
                    name: "p_layers".to_string(),
                    param_type: ParameterType::IntRange {
                        int_range: (1, 5),
                    },
                },
            ],
            initial_hypothesis: Some("QAOA with p=2 layers".to_string()),
        },
        _ => ResearchObjective {
            name: "General Quantum Research".to_string(),
            description: query.to_string(),
            target: Target {
                metric: "fidelity".to_string(),
                condition: "> 0.95".to_string(),
                ideal: Some(1.0),
            },
            constraints: Constraints::default(),
            search_space: vec![],
            initial_hypothesis: None,
        },
    };
    
    InterpretedQuery {
        original: query.to_string(),
        intent,
        objective,
        confidence: if intent == QueryIntent::General { 0.5 } else { 0.85 },
        explanation: format!("Interpreted as {:?} with {} qubits", intent, num_qubits),
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterpretedQuery {
    pub original: String,
    pub intent: QueryIntent,
    pub objective: ResearchObjective,
    pub confidence: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QueryIntent {
    BellViolation,
    GroundStateEnergy,
    Optimization,
    Search,
    Teleportation,
    ErrorCorrection,
    General,
}

fn extract_number(text: &str, keywords: &[&str]) -> Option<usize> {
    for keyword in keywords {
        if let Some(pos) = text.find(keyword) {
            let before = &text[..pos];
            let words: Vec<&str> = before.split_whitespace().collect();
            if let Some(last) = words.last() {
                if let Ok(n) = last.parse::<usize>() {
                    return Some(n);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_interpret_bell_query() {
        let result = interpret_query("Can I violate Bell inequality with 4 qubits?");
        assert_eq!(result.intent, QueryIntent::BellViolation);
    }
    
    #[test]
    fn test_interpret_vqe_query() {
        let result = interpret_query("Find ground state energy of H2 molecule");
        assert_eq!(result.intent, QueryIntent::GroundStateEnergy);
    }
}
