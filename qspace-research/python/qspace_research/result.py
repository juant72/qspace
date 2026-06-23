"""
Research Result - Container for QARS research outcomes
"""

from dataclasses import dataclass, field
from typing import Optional, Dict, Any, List
import json


@dataclass
class ResearchResult:
    """
    Result of a QARS research session.
    
    Attributes:
        success: Whether the research objective was achieved
        session_id: Unique identifier for the session
        iterations: Number of iterations performed
        metric_name: Name of the target metric
        metric_value: Best value achieved for the metric
        hypothesis: Description of the winning hypothesis
        code: Generated Tayni code that achieved the result
        history: List of all iterations with their results
        messages: Log messages from the research process
    """
    success: bool
    session_id: str
    iterations: int
    metric_name: str
    metric_value: float
    hypothesis: str
    code: str
    history: List[Dict[str, Any]] = field(default_factory=list)
    messages: List[Dict[str, Any]] = field(default_factory=list)
    
    @classmethod
    def from_status(cls, status: Dict[str, Any]) -> "ResearchResult":
        """Create a ResearchResult from a status response."""
        best = status.get("current_best", {})
        progress = status.get("progress", {})
        
        return cls(
            success=status.get("status") == "success",
            session_id=status.get("session_id", ""),
            iterations=progress.get("iteration", 0),
            metric_name=best.get("metric_name", "unknown"),
            metric_value=best.get("metric_value", 0.0),
            hypothesis=best.get("hypothesis", ""),
            code=best.get("code_snippet", ""),
            history=[],
            messages=status.get("messages", []),
        )
    
    def __repr__(self) -> str:
        status = "✓ SUCCESS" if self.success else "✗ NOT FOUND"
        return (
            f"ResearchResult({status})\n"
            f"  Metric: {self.metric_name} = {self.metric_value:.4f}\n"
            f"  Iterations: {self.iterations}\n"
            f"  Hypothesis: {self.hypothesis[:50]}..."
        )
    
    def _repr_html_(self) -> str:
        """Rich HTML representation for Jupyter notebooks."""
        status_color = "#10b981" if self.success else "#f59e0b"
        status_text = "SUCCESS" if self.success else "NOT FOUND"
        
        return f"""
        <div style="font-family: system-ui; padding: 1rem; background: #1a1a25; border-radius: 8px; color: #f1f5f9;">
            <div style="display: flex; align-items: center; gap: 0.5rem; margin-bottom: 1rem;">
                <span style="background: {status_color}; color: white; padding: 0.25rem 0.75rem; border-radius: 9999px; font-size: 0.75rem; font-weight: 600;">
                    {status_text}
                </span>
                <span style="color: #94a3b8; font-size: 0.875rem;">Session: {self.session_id[:8]}...</span>
            </div>
            
            <div style="display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; margin-bottom: 1rem;">
                <div style="background: #12121a; padding: 1rem; border-radius: 6px; text-align: center;">
                    <div style="font-size: 1.5rem; font-weight: 600; color: #818cf8;">{self.metric_value:.4f}</div>
                    <div style="font-size: 0.75rem; color: #94a3b8;">{self.metric_name}</div>
                </div>
                <div style="background: #12121a; padding: 1rem; border-radius: 6px; text-align: center;">
                    <div style="font-size: 1.5rem; font-weight: 600; color: #818cf8;">{self.iterations}</div>
                    <div style="font-size: 0.75rem; color: #94a3b8;">Iterations</div>
                </div>
                <div style="background: #12121a; padding: 1rem; border-radius: 6px; text-align: center;">
                    <div style="font-size: 1.5rem; font-weight: 600; color: {'#10b981' if self.success else '#f59e0b'};">{'✓' if self.success else '✗'}</div>
                    <div style="font-size: 0.75rem; color: #94a3b8;">Target</div>
                </div>
            </div>
            
            <div style="margin-bottom: 1rem;">
                <div style="font-size: 0.75rem; color: #94a3b8; margin-bottom: 0.25rem;">Hypothesis</div>
                <div style="color: #f1f5f9;">{self.hypothesis}</div>
            </div>
            
            <div>
                <div style="font-size: 0.75rem; color: #94a3b8; margin-bottom: 0.25rem;">Generated Code</div>
                <pre style="background: #0a0a0f; padding: 0.75rem; border-radius: 6px; overflow-x: auto; font-family: monospace; font-size: 0.8rem; color: #f1f5f9; margin: 0;">{self.code}</pre>
            </div>
        </div>
        """
    
    def plot(self, figsize: tuple = (10, 4)):
        """
        Plot the research progress.
        
        Requires matplotlib to be installed.
        """
        try:
            import matplotlib.pyplot as plt
            import matplotlib.patches as mpatches
        except ImportError:
            print("matplotlib is required for plotting. Install with: pip install matplotlib")
            return
        
        if not self.history:
            print("No history data available for plotting.")
            return
        
        fig, (ax1, ax2) = plt.subplots(1, 2, figsize=figsize)
        
        # Plot metric over iterations
        iterations = list(range(1, len(self.history) + 1))
        values = [h.get("metric_value", 0) for h in self.history]
        
        ax1.plot(iterations, values, 'o-', color='#6366f1', linewidth=2, markersize=6)
        ax1.axhline(y=2.0, color='#10b981', linestyle='--', label='Target (Bell limit)')
        ax1.set_xlabel('Iteration')
        ax1.set_ylabel(self.metric_name)
        ax1.set_title('Research Progress')
        ax1.legend()
        ax1.grid(True, alpha=0.3)
        
        # Plot final result
        colors = ['#10b981' if self.success else '#f59e0b']
        ax2.bar([self.metric_name], [self.metric_value], color=colors)
        ax2.axhline(y=2.0, color='#ef4444', linestyle='--', alpha=0.7)
        ax2.set_ylabel('Value')
        ax2.set_title('Final Result')
        
        plt.tight_layout()
        plt.show()
    
    def to_dict(self) -> Dict[str, Any]:
        """Convert to dictionary."""
        return {
            "success": self.success,
            "session_id": self.session_id,
            "iterations": self.iterations,
            "metric_name": self.metric_name,
            "metric_value": self.metric_value,
            "hypothesis": self.hypothesis,
            "code": self.code,
            "history": self.history,
            "messages": self.messages,
        }
    
    def to_json(self, indent: int = 2) -> str:
        """Convert to JSON string."""
        return json.dumps(self.to_dict(), indent=indent)
    
    def export_latex(self) -> str:
        """Export result as LaTeX for papers."""
        return f"""
\\begin{{table}}[h]
\\centering
\\begin{{tabular}}{{|l|r|}}
\\hline
\\textbf{{Metric}} & \\textbf{{Value}} \\\\
\\hline
{self.metric_name} & {self.metric_value:.4f} \\\\
Iterations & {self.iterations} \\\\
Success & {'Yes' if self.success else 'No'} \\\\
\\hline
\\end{{tabular}}
\\caption{{QARS Research Result}}
\\label{{tab:qars_result}}
\\end{{table}}

\\begin{{lstlisting}}[language=Python, caption={{Generated Tayni Code}}]
{self.code}
\\end{{lstlisting}}
"""
