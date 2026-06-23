"""
QARS - QSpace Autonomous Research System
Python bindings for Jupyter notebooks

Usage:
    from qspace_research import ask, research
    
    # Simple query
    result = ask("Can I violate Bell inequality with 4 qubits?")
    result.plot()
    
    # Structured research
    result = research(
        objective="Bell violation",
        target={"metric": "chsh", "condition": "> 2.0"},
        max_iterations=20
    )
"""

from .client import QARSClient, ask, research
from .result import ResearchResult
from .objective import ResearchObjective, Target, Constraint

__version__ = "0.1.0"
__all__ = [
    "QARSClient",
    "ask",
    "research", 
    "ResearchResult",
    "ResearchObjective",
    "Target",
    "Constraint",
]
