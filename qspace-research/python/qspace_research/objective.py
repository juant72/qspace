"""
Research Objective - Structured definition of research goals
"""

from dataclasses import dataclass, field
from typing import Dict, Any, List, Optional


@dataclass
class Target:
    """Target metric and condition for research."""
    metric: str
    condition: str
    threshold: float = 0.0
    
    def to_dict(self) -> Dict[str, Any]:
        return {
            "metric": self.metric,
            "condition": self.condition,
            "threshold": self.threshold,
        }
    
    @classmethod
    def from_dict(cls, data: Dict[str, Any]) -> "Target":
        return cls(
            metric=data.get("metric", ""),
            condition=data.get("condition", ""),
            threshold=data.get("threshold", 0.0),
        )


@dataclass
class Constraint:
    """A constraint on the research."""
    name: str
    value: str
    
    def to_dict(self) -> Dict[str, Any]:
        return {"name": self.name, "value": self.value}


@dataclass
class ResearchObjective:
    """
    A structured research objective for QARS.
    
    Attributes:
        name: Short name for the objective
        description: Detailed description
        target: Target metric and condition
        constraints: Constraints on the search
        search_space: Parameters to explore
    """
    name: str
    description: str
    target: Dict[str, Any]
    constraints: Dict[str, Any] = field(default_factory=dict)
    search_space: Dict[str, List[str]] = field(default_factory=dict)
    
    def to_dict(self) -> Dict[str, Any]:
        """Convert to dictionary for API."""
        # Parse target
        target_obj = Target(
            metric=self.target.get("metric", ""),
            condition=self.target.get("condition", ""),
            threshold=self._parse_threshold(self.target.get("condition", "")),
        )
        
        # Convert constraints
        constraint_list = [
            {"name": k, "value": str(v)}
            for k, v in self.constraints.items()
        ]
        
        # Convert search space
        search_params = [
            {"name": k, "values": v}
            for k, v in self.search_space.items()
        ]
        
        return {
            "name": self.name,
            "description": self.description,
            "target": target_obj.to_dict(),
            "constraints": constraint_list,
            "search_space": search_params,
        }
    
    def _parse_threshold(self, condition: str) -> float:
        """Extract threshold value from condition string."""
        import re
        match = re.search(r'[\d.]+', condition)
        if match:
            return float(match.group())
        return 0.0
    
    @classmethod
    def bell_violation(cls, num_qubits: int = 2) -> "ResearchObjective":
        """Create a Bell violation research objective."""
        return cls(
            name="Bell Violation",
            description=f"Find configuration that violates Bell inequality with {num_qubits} qubits",
            target={"metric": "chsh", "condition": "> 2.0"},
            constraints={"num_qubits": num_qubits},
            search_space={
                "state_type": ["singlet", "triplet", "bell_phi", "bell_psi"],
                "measurement_basis": ["optimal", "standard", "random"],
            },
        )
    
    @classmethod
    def ground_state_energy(cls, molecule: str = "H2", num_qubits: int = 2) -> "ResearchObjective":
        """Create a VQE ground state energy objective."""
        return cls(
            name=f"Ground State Energy ({molecule})",
            description=f"Find ground state energy of {molecule} using VQE",
            target={"metric": "energy", "condition": "minimize"},
            constraints={"molecule": molecule, "num_qubits": num_qubits},
            search_space={
                "ansatz": ["hardware_efficient", "uccsd", "hea"],
                "depth": ["1", "2", "3", "4"],
                "optimizer": ["gradient_descent", "adam", "spsa"],
            },
        )
    
    @classmethod
    def qaoa_optimization(cls, problem: str = "maxcut", num_nodes: int = 4) -> "ResearchObjective":
        """Create a QAOA optimization objective."""
        return cls(
            name=f"QAOA {problem.upper()}",
            description=f"Optimize {problem} problem with {num_nodes} nodes using QAOA",
            target={"metric": "approximation_ratio", "condition": "> 0.9"},
            constraints={"problem": problem, "num_nodes": num_nodes},
            search_space={
                "p_layers": ["1", "2", "3", "4", "5"],
                "mixer": ["x", "xy", "grover"],
            },
        )
