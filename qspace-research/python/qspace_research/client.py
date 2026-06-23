"""
QARS Client - HTTP client for the QARS server
"""

import requests
import time
from typing import Optional, Dict, Any, Generator
from dataclasses import dataclass
import json

from .result import ResearchResult
from .objective import ResearchObjective


class QARSClient:
    """Client for interacting with the QARS server."""
    
    def __init__(self, base_url: str = "http://localhost:8080"):
        self.base_url = base_url.rstrip("/")
        self._session = requests.Session()
    
    def health(self) -> Dict[str, Any]:
        """Check server health."""
        resp = self._session.get(f"{self.base_url}/api/health")
        resp.raise_for_status()
        return resp.json()
    
    def interpret(self, query: str) -> Dict[str, Any]:
        """Interpret a natural language query into a structured objective."""
        resp = self._session.post(
            f"{self.base_url}/api/interpret",
            json={"query": query}
        )
        resp.raise_for_status()
        return resp.json()
    
    def start_research(
        self,
        query: Optional[str] = None,
        objective: Optional[ResearchObjective] = None,
        max_iterations: int = 20,
        timeout_seconds: int = 300,
    ) -> str:
        """Start a new research session. Returns session ID."""
        payload = {
            "config": {
                "max_iterations": max_iterations,
                "timeout_seconds": timeout_seconds,
                "stream": True,
            }
        }
        
        if query:
            payload["query"] = query
        elif objective:
            payload["objective"] = objective.to_dict()
        else:
            raise ValueError("Either query or objective must be provided")
        
        resp = self._session.post(
            f"{self.base_url}/api/research",
            json=payload
        )
        resp.raise_for_status()
        return resp.json()["session_id"]
    
    def get_status(self, session_id: str) -> Dict[str, Any]:
        """Get the current status of a research session."""
        resp = self._session.get(f"{self.base_url}/api/research/{session_id}")
        resp.raise_for_status()
        return resp.json()
    
    def stream_progress(self, session_id: str) -> Generator[Dict[str, Any], None, None]:
        """Stream progress updates from a research session."""
        resp = self._session.get(
            f"{self.base_url}/api/research/{session_id}/stream",
            stream=True
        )
        resp.raise_for_status()
        
        for line in resp.iter_lines():
            if line:
                line = line.decode("utf-8")
                if line.startswith("data: "):
                    data = json.loads(line[6:])
                    yield data
                    if data.get("status") in ["success", "exhausted", "error"]:
                        break
    
    def research(
        self,
        query: Optional[str] = None,
        objective: Optional[ResearchObjective] = None,
        max_iterations: int = 20,
        timeout_seconds: int = 300,
        verbose: bool = True,
    ) -> ResearchResult:
        """
        Run a complete research session and return the result.
        
        Args:
            query: Natural language research query
            objective: Structured research objective
            max_iterations: Maximum number of iterations
            timeout_seconds: Timeout in seconds
            verbose: Print progress updates
        
        Returns:
            ResearchResult with the outcome
        """
        session_id = self.start_research(
            query=query,
            objective=objective,
            max_iterations=max_iterations,
            timeout_seconds=timeout_seconds,
        )
        
        if verbose:
            print(f"🔬 Research session started: {session_id}")
            print("=" * 60)
        
        final_status = None
        
        try:
            for status in self.stream_progress(session_id):
                final_status = status
                
                if verbose:
                    progress = status.get("progress", {})
                    iteration = progress.get("iteration", 0)
                    max_iter = progress.get("max_iterations", max_iterations)
                    percent = progress.get("percent", 0)
                    
                    best = status.get("current_best", {})
                    metric_name = best.get("metric_name", "?")
                    metric_value = best.get("metric_value", 0)
                    
                    bar_width = 30
                    filled = int(bar_width * percent / 100)
                    bar = "█" * filled + "░" * (bar_width - filled)
                    
                    print(f"\r[{bar}] {iteration}/{max_iter} | {metric_name}={metric_value:.4f}", end="", flush=True)
                
                if status.get("status") in ["success", "exhausted", "error"]:
                    break
        except KeyboardInterrupt:
            if verbose:
                print("\n⚠️ Research interrupted by user")
        
        if verbose:
            print()
            print("=" * 60)
            if final_status:
                if final_status.get("status") == "success":
                    print("🎉 SUCCESS! Target achieved.")
                elif final_status.get("status") == "exhausted":
                    print("⚠️ Search exhausted without finding solution.")
                else:
                    print(f"Status: {final_status.get('status')}")
        
        return ResearchResult.from_status(final_status or {})


# Global client instance
_default_client: Optional[QARSClient] = None


def get_client(base_url: str = "http://localhost:8080") -> QARSClient:
    """Get or create the default QARS client."""
    global _default_client
    if _default_client is None or _default_client.base_url != base_url:
        _default_client = QARSClient(base_url)
    return _default_client


def ask(
    query: str,
    max_iterations: int = 20,
    verbose: bool = True,
    base_url: str = "http://localhost:8080",
) -> ResearchResult:
    """
    Ask a quantum research question in natural language.
    
    This is the simplest way to use QARS. Just describe what you want
    to investigate and QARS will autonomously search for a solution.
    
    Args:
        query: Natural language research question
        max_iterations: Maximum search iterations
        verbose: Print progress
        base_url: QARS server URL
    
    Returns:
        ResearchResult with findings
    
    Example:
        >>> result = ask("Can I violate Bell inequality with 4 qubits?")
        >>> result.plot()
        >>> print(result.code)
    """
    client = get_client(base_url)
    return client.research(query=query, max_iterations=max_iterations, verbose=verbose)


def research(
    objective: str,
    target: Dict[str, Any],
    constraints: Optional[Dict[str, Any]] = None,
    search_space: Optional[Dict[str, list]] = None,
    max_iterations: int = 20,
    verbose: bool = True,
    base_url: str = "http://localhost:8080",
) -> ResearchResult:
    """
    Run structured quantum research with explicit objective.
    
    Args:
        objective: Name/description of the research objective
        target: Dict with "metric" and "condition" (e.g., {"metric": "chsh", "condition": "> 2.0"})
        constraints: Optional constraints (e.g., {"num_qubits": 4})
        search_space: Optional parameter search space
        max_iterations: Maximum iterations
        verbose: Print progress
        base_url: QARS server URL
    
    Returns:
        ResearchResult with findings
    
    Example:
        >>> result = research(
        ...     objective="Bell violation",
        ...     target={"metric": "chsh", "condition": "> 2.0"},
        ...     constraints={"num_qubits": 4},
        ... )
    """
    obj = ResearchObjective(
        name=objective,
        description=objective,
        target=target,
        constraints=constraints or {},
        search_space=search_space or {},
    )
    
    client = get_client(base_url)
    return client.research(objective=obj, max_iterations=max_iterations, verbose=verbose)
