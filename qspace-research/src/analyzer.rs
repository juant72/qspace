//! Result analysis

use serde::{Deserialize, Serialize};
use crate::executor::ExperimentResult;
use crate::objective::ResearchObjective;

/// Analysis of experiment results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Analysis {
    /// Primary metric being tracked
    pub primary_metric: Metric,
    /// All computed metrics
    pub metrics: Vec<Metric>,
    /// Whether target was met
    pub target_met: bool,
    /// Gap to target (negative if exceeded)
    pub gap: f64,
    /// Comparison to previous results
    pub improvement: Option<f64>,
    /// Statistical confidence
    pub confidence: f64,
    /// Insights from analysis
    pub insights: Vec<String>,
}

/// A computed metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub value: f64,
    pub uncertainty: Option<f64>,
    pub unit: Option<String>,
}

/// Analyzer for experiment results
pub struct Analyzer {
    objective: ResearchObjective,
    history: Vec<ExperimentResult>,
}

impl Analyzer {
    pub fn new(objective: ResearchObjective) -> Self {
        Self {
            objective,
            history: Vec::new(),
        }
    }
    
    /// Analyze a new result
    pub fn analyze(&mut self, result: &ExperimentResult) -> Analysis {
        let target = &self.objective.target;
        
        // Get primary metric value
        let primary_value = result.metrics
            .get(&target.metric)
            .copied()
            .unwrap_or(result.primary_value);
        
        let primary_metric = Metric {
            name: target.metric.clone(),
            value: primary_value,
            uncertainty: result.measurements.first()
                .and_then(|m| m.uncertainty),
            unit: None,
        };
        
        // Check if target met
        let target_met = target.is_met(primary_value);
        let gap = target.gap(primary_value);
        
        // Calculate improvement from previous
        let improvement = self.history.last().map(|prev| {
            let prev_value = prev.metrics
                .get(&target.metric)
                .copied()
                .unwrap_or(prev.primary_value);
            primary_value - prev_value
        });
        
        // Compute confidence based on uncertainty
        let confidence = result.measurements.first()
            .and_then(|m| m.uncertainty)
            .map(|u| 1.0 - (u / primary_value.abs().max(0.001)))
            .unwrap_or(0.95)
            .max(0.0)
            .min(1.0);
        
        // Generate insights
        let mut insights = Vec::new();
        
        if target_met {
            insights.push(format!("Target {} {} achieved!", target.metric, target.condition));
        } else {
            insights.push(format!("Gap to target: {:.4}", gap.abs()));
        }
        
        if let Some(imp) = improvement {
            if imp > 0.0 {
                insights.push(format!("Improved by {:.4} from previous", imp));
            } else if imp < 0.0 {
                insights.push(format!("Decreased by {:.4} from previous", imp.abs()));
            }
        }
        
        // Add to history
        self.history.push(result.clone());
        
        Analysis {
            primary_metric,
            metrics: result.metrics.iter()
                .map(|(k, v)| Metric {
                    name: k.clone(),
                    value: *v,
                    uncertainty: None,
                    unit: None,
                })
                .collect(),
            target_met,
            gap,
            improvement,
            confidence,
            insights,
        }
    }
    
    /// Get best result so far
    pub fn best_result(&self) -> Option<&ExperimentResult> {
        let target = &self.objective.target;
        
        self.history.iter()
            .max_by(|a, b| {
                let va = a.metrics.get(&target.metric).copied().unwrap_or(a.primary_value);
                let vb = b.metrics.get(&target.metric).copied().unwrap_or(b.primary_value);
                
                // For ">" conditions, higher is better
                // For "<" conditions, lower is better
                if target.condition.starts_with('>') {
                    va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    vb.partial_cmp(&va).unwrap_or(std::cmp::Ordering::Equal)
                }
            })
    }
    
    /// Get history
    pub fn history(&self) -> &[ExperimentResult] {
        &self.history
    }
    
    /// Compute statistics over history
    pub fn statistics(&self) -> HistoryStatistics {
        let target = &self.objective.target;
        
        let values: Vec<f64> = self.history.iter()
            .map(|r| r.metrics.get(&target.metric).copied().unwrap_or(r.primary_value))
            .collect();
        
        if values.is_empty() {
            return HistoryStatistics::default();
        }
        
        let n = values.len() as f64;
        let mean = values.iter().sum::<f64>() / n;
        let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
        let std_dev = variance.sqrt();
        
        let min = values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        
        HistoryStatistics {
            count: values.len(),
            mean,
            std_dev,
            min,
            max,
            trend: self.compute_trend(&values),
        }
    }
    
    fn compute_trend(&self, values: &[f64]) -> Trend {
        if values.len() < 3 {
            return Trend::Unknown;
        }
        
        // Simple linear regression
        let n = values.len() as f64;
        let x_mean = (n - 1.0) / 2.0;
        let y_mean = values.iter().sum::<f64>() / n;
        
        let mut num = 0.0;
        let mut den = 0.0;
        
        for (i, &y) in values.iter().enumerate() {
            let x = i as f64;
            num += (x - x_mean) * (y - y_mean);
            den += (x - x_mean).powi(2);
        }
        
        let slope = if den > 0.0 { num / den } else { 0.0 };
        
        if slope > 0.01 {
            Trend::Improving
        } else if slope < -0.01 {
            Trend::Degrading
        } else {
            Trend::Stable
        }
    }
}

/// Statistics over experiment history
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryStatistics {
    pub count: usize,
    pub mean: f64,
    pub std_dev: f64,
    pub min: f64,
    pub max: f64,
    pub trend: Trend,
}

/// Trend direction
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub enum Trend {
    Improving,
    Stable,
    Degrading,
    #[default]
    Unknown,
}
