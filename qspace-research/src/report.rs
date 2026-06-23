//! Report generation

use serde::{Deserialize, Serialize};
use crate::executor::ExperimentResult;
use crate::analyzer::Analysis;
use crate::ResearchResult;

/// Report format
#[derive(Debug, Clone, Copy)]
pub enum ReportFormat {
    Text,
    Markdown,
    Json,
    Html,
}

/// Research report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub title: String,
    pub summary: String,
    pub iterations: usize,
    pub success: bool,
    pub best_result: Option<ResultSummary>,
    pub history: Vec<ResultSummary>,
    pub insights: Vec<String>,
}

/// Summary of a single result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultSummary {
    pub iteration: usize,
    pub hypothesis: String,
    pub primary_value: f64,
    pub target_met: bool,
}

impl Report {
    /// Generate report from research result
    pub fn from_result(result: &ResearchResult, objective_name: &str) -> Self {
        match result {
            ResearchResult::Success { iterations, solution, history, .. } => {
                Self {
                    title: format!("Research Report: {}", objective_name),
                    summary: format!(
                        "SUCCESS: Found solution after {} iterations. Final value: {:.4}",
                        iterations,
                        solution.analysis.primary_metric.value
                    ),
                    iterations: *iterations,
                    success: true,
                    best_result: Some(ResultSummary {
                        iteration: *iterations,
                        hypothesis: solution.hypothesis.description.clone(),
                        primary_value: solution.analysis.primary_metric.value,
                        target_met: true,
                    }),
                    history: history.iter().enumerate().map(|(i, r)| ResultSummary {
                        iteration: i + 1,
                        hypothesis: format!("Iteration {}", i + 1),
                        primary_value: r.primary_value,
                        target_met: false,
                    }).collect(),
                    insights: solution.analysis.insights.clone(),
                }
            }
            ResearchResult::Exhausted { iterations, reason, best_result, history, .. } => {
                Self {
                    title: format!("Research Report: {}", objective_name),
                    summary: format!(
                        "EXHAUSTED: {} after {} iterations.",
                        reason,
                        iterations
                    ),
                    iterations: *iterations,
                    success: false,
                    best_result: best_result.as_ref().map(|r| ResultSummary {
                        iteration: *iterations,
                        hypothesis: "Best found".to_string(),
                        primary_value: r.primary_value,
                        target_met: false,
                    }),
                    history: history.iter().enumerate().map(|(i, r)| ResultSummary {
                        iteration: i + 1,
                        hypothesis: format!("Iteration {}", i + 1),
                        primary_value: r.primary_value,
                        target_met: false,
                    }).collect(),
                    insights: vec![reason.clone()],
                }
            }
        }
    }
    
    /// Render report in specified format
    pub fn render(&self, format: ReportFormat) -> String {
        match format {
            ReportFormat::Text => self.render_text(),
            ReportFormat::Markdown => self.render_markdown(),
            ReportFormat::Json => self.render_json(),
            ReportFormat::Html => self.render_html(),
        }
    }
    
    fn render_text(&self) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("═══════════════════════════════════════════════════════════════════\n"));
        output.push_str(&format!("{}\n", self.title));
        output.push_str(&format!("═══════════════════════════════════════════════════════════════════\n\n"));
        
        output.push_str(&format!("Summary: {}\n\n", self.summary));
        output.push_str(&format!("Iterations: {}\n", self.iterations));
        output.push_str(&format!("Success: {}\n\n", if self.success { "YES" } else { "NO" }));
        
        if let Some(best) = &self.best_result {
            output.push_str("Best Result:\n");
            output.push_str(&format!("  Hypothesis: {}\n", best.hypothesis));
            output.push_str(&format!("  Value: {:.4}\n", best.primary_value));
            output.push_str(&format!("  Target Met: {}\n\n", best.target_met));
        }
        
        if !self.insights.is_empty() {
            output.push_str("Insights:\n");
            for insight in &self.insights {
                output.push_str(&format!("  - {}\n", insight));
            }
        }
        
        output
    }
    
    fn render_markdown(&self) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("# {}\n\n", self.title));
        output.push_str(&format!("## Summary\n\n{}\n\n", self.summary));
        output.push_str(&format!("- **Iterations:** {}\n", self.iterations));
        output.push_str(&format!("- **Success:** {}\n\n", if self.success { "Yes" } else { "No" }));
        
        if let Some(best) = &self.best_result {
            output.push_str("## Best Result\n\n");
            output.push_str(&format!("| Property | Value |\n"));
            output.push_str(&format!("|----------|-------|\n"));
            output.push_str(&format!("| Hypothesis | {} |\n", best.hypothesis));
            output.push_str(&format!("| Value | {:.4} |\n", best.primary_value));
            output.push_str(&format!("| Target Met | {} |\n\n", best.target_met));
        }
        
        if !self.insights.is_empty() {
            output.push_str("## Insights\n\n");
            for insight in &self.insights {
                output.push_str(&format!("- {}\n", insight));
            }
        }
        
        output
    }
    
    fn render_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }
    
    fn render_html(&self) -> String {
        format!(r#"<!DOCTYPE html>
<html>
<head>
    <title>{}</title>
    <style>
        body {{ font-family: sans-serif; max-width: 800px; margin: 0 auto; padding: 20px; }}
        h1 {{ color: #333; }}
        .success {{ color: green; }}
        .failure {{ color: red; }}
        table {{ border-collapse: collapse; width: 100%; }}
        th, td {{ border: 1px solid #ddd; padding: 8px; text-align: left; }}
        th {{ background-color: #4CAF50; color: white; }}
    </style>
</head>
<body>
    <h1>{}</h1>
    <p><strong>Summary:</strong> {}</p>
    <p><strong>Iterations:</strong> {}</p>
    <p><strong>Success:</strong> <span class="{}">{}</span></p>
</body>
</html>"#,
            self.title,
            self.title,
            self.summary,
            self.iterations,
            if self.success { "success" } else { "failure" },
            if self.success { "Yes" } else { "No" }
        )
    }
}
