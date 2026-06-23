//! Research objective definition

use serde::{Deserialize, Serialize};

/// A research objective that defines what we're trying to achieve
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchObjective {
    /// Name of the research
    pub name: String,
    /// Description of what we're trying to find
    pub description: String,
    /// Target metric and condition
    pub target: Target,
    /// Constraints on the search
    pub constraints: Constraints,
    /// Parameters to search over
    pub search_space: Vec<SearchParameter>,
    /// Initial hypothesis (optional)
    pub initial_hypothesis: Option<String>,
}

/// Target metric and success condition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Target {
    /// Name of the metric (e.g., "chsh_parameter", "fidelity")
    pub metric: String,
    /// Condition for success (e.g., "> 2.0", "< 0.01", "== 1.0")
    pub condition: String,
    /// Ideal value (for reporting)
    pub ideal: Option<f64>,
}

impl Target {
    pub fn is_met(&self, value: f64) -> bool {
        let parts: Vec<&str> = self.condition.split_whitespace().collect();
        if parts.len() != 2 {
            return false;
        }
        
        let op = parts[0];
        let threshold: f64 = parts[1].parse().unwrap_or(0.0);
        
        match op {
            ">" => value > threshold,
            ">=" => value >= threshold,
            "<" => value < threshold,
            "<=" => value <= threshold,
            "==" => (value - threshold).abs() < 1e-10,
            _ => false,
        }
    }
    
    pub fn gap(&self, value: f64) -> f64 {
        let parts: Vec<&str> = self.condition.split_whitespace().collect();
        if parts.len() != 2 {
            return f64::INFINITY;
        }
        
        let threshold: f64 = parts[1].parse().unwrap_or(0.0);
        threshold - value
    }
}

/// Constraints on the research
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constraints {
    /// Maximum number of iterations
    pub max_iterations: usize,
    /// Maximum qubits to use
    pub max_qubits: usize,
    /// Timeout per experiment in seconds
    pub timeout_seconds: u64,
    /// Maximum total time in seconds
    pub max_total_time: Option<u64>,
}

impl Default for Constraints {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            max_qubits: 10,
            timeout_seconds: 60,
            max_total_time: None,
        }
    }
}

/// A parameter in the search space
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchParameter {
    /// Parameter name
    pub name: String,
    /// Parameter type
    #[serde(flatten)]
    pub param_type: ParameterType,
}

/// Type of search parameter
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParameterType {
    /// Continuous range
    Range {
        range: (f64, f64),
        scale: Option<String>, // "linear", "log"
    },
    /// Discrete values
    Values {
        values: Vec<String>,
    },
    /// Integer range
    IntRange {
        int_range: (i64, i64),
    },
}

impl ResearchObjective {
    /// Load from YAML file
    pub fn from_yaml(yaml: &str) -> Result<Self, serde_yaml::Error> {
        serde_yaml::from_str(yaml)
    }
    
    /// Load from JSON file
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
    
    /// Create a simple objective
    pub fn simple(name: &str, metric: &str, condition: &str) -> Self {
        Self {
            name: name.to_string(),
            description: format!("Find conditions where {} {}", metric, condition),
            target: Target {
                metric: metric.to_string(),
                condition: condition.to_string(),
                ideal: None,
            },
            constraints: Constraints::default(),
            search_space: Vec::new(),
            initial_hypothesis: None,
        }
    }
    
    /// Builder: add search parameter
    pub fn with_parameter(mut self, name: &str, param_type: ParameterType) -> Self {
        self.search_space.push(SearchParameter {
            name: name.to_string(),
            param_type,
        });
        self
    }
    
    /// Builder: set max iterations
    pub fn with_max_iterations(mut self, max: usize) -> Self {
        self.constraints.max_iterations = max;
        self
    }
    
    /// Builder: set initial hypothesis
    pub fn with_hypothesis(mut self, hypothesis: &str) -> Self {
        self.initial_hypothesis = Some(hypothesis.to_string());
        self
    }
}

/// Constraint type for validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Constraint {
    pub name: String,
    pub condition: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_target_is_met() {
        let target = Target {
            metric: "chsh".to_string(),
            condition: "> 2.0".to_string(),
            ideal: Some(2.828),
        };
        
        assert!(!target.is_met(1.5));
        assert!(!target.is_met(2.0));
        assert!(target.is_met(2.1));
        assert!(target.is_met(2.828));
    }
    
    #[test]
    fn test_objective_from_yaml() {
        let yaml = r#"
name: "Bell Test"
description: "Test Bell violation"
target:
  metric: "chsh"
  condition: "> 2.0"
  ideal: 2.828
constraints:
  max_iterations: 50
  max_qubits: 4
  timeout_seconds: 30
search_space: []
"#;
        
        let obj = ResearchObjective::from_yaml(yaml).unwrap();
        assert_eq!(obj.name, "Bell Test");
        assert_eq!(obj.constraints.max_iterations, 50);
    }
}
