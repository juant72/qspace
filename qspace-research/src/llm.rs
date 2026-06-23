//! LLM Integration for intelligent query interpretation and code generation
//!
//! Supports multiple LLM providers: OpenAI, Anthropic, local models

use serde::{Deserialize, Serialize};
use std::env;

/// LLM provider configuration
#[derive(Debug, Clone)]
pub enum LLMProvider {
    OpenAI { api_key: String, model: String },
    Anthropic { api_key: String, model: String },
    Local { endpoint: String },
}

impl LLMProvider {
    /// Create from environment variables
    pub fn from_env() -> Option<Self> {
        if let Ok(key) = env::var("OPENAI_API_KEY") {
            return Some(Self::OpenAI {
                api_key: key,
                model: env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4".to_string()),
            });
        }
        
        if let Ok(key) = env::var("ANTHROPIC_API_KEY") {
            return Some(Self::Anthropic {
                api_key: key,
                model: env::var("ANTHROPIC_MODEL").unwrap_or_else(|_| "claude-3-sonnet-20240229".to_string()),
            });
        }
        
        if let Ok(endpoint) = env::var("LOCAL_LLM_ENDPOINT") {
            return Some(Self::Local { endpoint });
        }
        
        None
    }
}

/// LLM client for QARS
pub struct LLMClient {
    provider: LLMProvider,
    client: reqwest::Client,
}

impl LLMClient {
    pub fn new(provider: LLMProvider) -> Self {
        Self {
            provider,
            client: reqwest::Client::new(),
        }
    }
    
    /// Interpret a natural language query into a structured research objective
    pub async fn interpret_query(&self, query: &str) -> Result<InterpretedObjective, LLMError> {
        let system_prompt = r#"You are a quantum computing research assistant. 
Your task is to interpret natural language queries about quantum experiments and convert them into structured research objectives.

For each query, extract:
1. The main research goal (e.g., "Bell violation", "ground state energy", "optimization")
2. The target metric and success condition
3. Any constraints mentioned (number of qubits, noise levels, topology)
4. Suggested search parameters

Respond in JSON format:
{
    "name": "short name",
    "description": "detailed description",
    "target": {
        "metric": "metric_name",
        "condition": "> X or < X or minimize/maximize",
        "threshold": number
    },
    "constraints": [{"name": "...", "value": "..."}],
    "search_space": [{"name": "param", "values": ["v1", "v2"]}],
    "confidence": 0.0-1.0,
    "explanation": "why you interpreted it this way"
}"#;

        let response = self.complete(system_prompt, query).await?;
        
        // Parse JSON response
        let parsed: InterpretedObjective = serde_json::from_str(&response)
            .map_err(|e| LLMError::ParseError(e.to_string()))?;
        
        Ok(parsed)
    }
    
    /// Generate Tayni code for a hypothesis
    pub async fn generate_code(&self, hypothesis: &str, objective: &str) -> Result<String, LLMError> {
        let system_prompt = r#"You are a quantum computing code generator.
Generate Tayni code (a quantum programming language) to test the given hypothesis.

Tayni syntax:
- `qreg q[n]` - declare n qubits
- `creg c[n]` - declare n classical bits
- `h q[i]` - Hadamard gate
- `x q[i]` - Pauli-X gate
- `cx q[i], q[j]` - CNOT gate
- `rz(theta) q[i]` - Z rotation
- `measure q[i] -> c[i]` - measurement

Generate clean, well-commented code that tests the hypothesis.
Only output the code, no explanations."#;

        let prompt = format!(
            "Objective: {}\nHypothesis: {}\n\nGenerate Tayni code:",
            objective, hypothesis
        );
        
        self.complete(system_prompt, &prompt).await
    }
    
    /// Analyze results and suggest next steps
    pub async fn analyze_results(
        &self,
        objective: &str,
        results: &[ResultSummary],
    ) -> Result<AnalysisSuggestion, LLMError> {
        let system_prompt = r#"You are a quantum computing research analyst.
Analyze the experimental results and suggest the next steps.

Consider:
1. Are we making progress toward the objective?
2. What patterns do you see in the results?
3. What should we try next?
4. Should we continue, adjust parameters, or conclude?

Respond in JSON:
{
    "assessment": "brief assessment",
    "patterns": ["pattern1", "pattern2"],
    "suggestion": "what to try next",
    "decision": "continue" | "adjust" | "conclude",
    "confidence": 0.0-1.0
}"#;

        let results_str = results.iter()
            .map(|r| format!("- {}: {:.4}", r.hypothesis, r.metric_value))
            .collect::<Vec<_>>()
            .join("\n");
        
        let prompt = format!(
            "Objective: {}\n\nResults so far:\n{}\n\nAnalyze:",
            objective, results_str
        );
        
        let response = self.complete(system_prompt, &prompt).await?;
        
        serde_json::from_str(&response)
            .map_err(|e| LLMError::ParseError(e.to_string()))
    }
    
    async fn complete(&self, system: &str, user: &str) -> Result<String, LLMError> {
        match &self.provider {
            LLMProvider::OpenAI { api_key, model } => {
                self.complete_openai(api_key, model, system, user).await
            }
            LLMProvider::Anthropic { api_key, model } => {
                self.complete_anthropic(api_key, model, system, user).await
            }
            LLMProvider::Local { endpoint } => {
                self.complete_local(endpoint, system, user).await
            }
        }
    }
    
    async fn complete_openai(
        &self,
        api_key: &str,
        model: &str,
        system: &str,
        user: &str,
    ) -> Result<String, LLMError> {
        #[derive(Serialize)]
        struct Request {
            model: String,
            messages: Vec<Message>,
            temperature: f32,
        }
        
        #[derive(Serialize)]
        struct Message {
            role: String,
            content: String,
        }
        
        #[derive(Deserialize)]
        struct Response {
            choices: Vec<Choice>,
        }
        
        #[derive(Deserialize)]
        struct Choice {
            message: MessageContent,
        }
        
        #[derive(Deserialize)]
        struct MessageContent {
            content: String,
        }
        
        let request = Request {
            model: model.to_string(),
            messages: vec![
                Message { role: "system".to_string(), content: system.to_string() },
                Message { role: "user".to_string(), content: user.to_string() },
            ],
            temperature: 0.7,
        };
        
        let response = self.client
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(e.to_string()))?;
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(LLMError::ApiError(format!("{}: {}", status, text)));
        }
        
        let data: Response = response.json().await
            .map_err(|e| LLMError::ParseError(e.to_string()))?;
        
        data.choices.first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| LLMError::ParseError("No response content".to_string()))
    }
    
    async fn complete_anthropic(
        &self,
        api_key: &str,
        model: &str,
        system: &str,
        user: &str,
    ) -> Result<String, LLMError> {
        #[derive(Serialize)]
        struct Request {
            model: String,
            max_tokens: u32,
            system: String,
            messages: Vec<Message>,
        }
        
        #[derive(Serialize)]
        struct Message {
            role: String,
            content: String,
        }
        
        #[derive(Deserialize)]
        struct Response {
            content: Vec<Content>,
        }
        
        #[derive(Deserialize)]
        struct Content {
            text: String,
        }
        
        let request = Request {
            model: model.to_string(),
            max_tokens: 4096,
            system: system.to_string(),
            messages: vec![
                Message { role: "user".to_string(), content: user.to_string() },
            ],
        };
        
        let response = self.client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("Content-Type", "application/json")
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(e.to_string()))?;
        
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(LLMError::ApiError(format!("{}: {}", status, text)));
        }
        
        let data: Response = response.json().await
            .map_err(|e| LLMError::ParseError(e.to_string()))?;
        
        data.content.first()
            .map(|c| c.text.clone())
            .ok_or_else(|| LLMError::ParseError("No response content".to_string()))
    }
    
    async fn complete_local(
        &self,
        endpoint: &str,
        system: &str,
        user: &str,
    ) -> Result<String, LLMError> {
        #[derive(Serialize)]
        struct Request {
            model: String,
            prompt: String,
            system: String,
            stream: bool,
        }
        
        #[derive(Deserialize)]
        struct Response {
            response: String,
        }
        
        // For Ollama, use the generate endpoint
        let request = Request {
            model: "deepseek-coder-v2:16b".to_string(),
            prompt: user.to_string(),
            system: system.to_string(),
            stream: false,
        };
        
        let url = if endpoint.contains("/api/") {
            endpoint.to_string()
        } else {
            format!("{}/api/generate", endpoint.trim_end_matches('/'))
        };
        
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| LLMError::NetworkError(e.to_string()))?;
        
        if !response.status().is_success() {
            let text = response.text().await.unwrap_or_default();
            return Err(LLMError::ApiError(text));
        }
        
        let data: Response = response.json().await
            .map_err(|e| LLMError::ParseError(e.to_string()))?;
        
        Ok(data.response)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterpretedObjective {
    pub name: String,
    pub description: String,
    pub target: TargetSpec,
    pub constraints: Vec<ConstraintSpec>,
    pub search_space: Vec<SearchParamSpec>,
    pub confidence: f64,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetSpec {
    pub metric: String,
    pub condition: String,
    pub threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstraintSpec {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchParamSpec {
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultSummary {
    pub hypothesis: String,
    pub metric_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSuggestion {
    pub assessment: String,
    pub patterns: Vec<String>,
    pub suggestion: String,
    pub decision: String,
    pub confidence: f64,
}

#[derive(Debug, thiserror::Error)]
pub enum LLMError {
    #[error("Network error: {0}")]
    NetworkError(String),
    
    #[error("API error: {0}")]
    ApiError(String),
    
    #[error("Parse error: {0}")]
    ParseError(String),
    
    #[error("No LLM provider configured")]
    NoProvider,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_provider_from_env() {
        // This will return None in test environment without env vars
        let provider = LLMProvider::from_env();
        // Just verify it doesn't panic
        let _ = provider;
    }
}
