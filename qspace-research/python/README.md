# QARS Python Client

Python bindings for the QSpace Autonomous Research System (QARS).

## Installation

```bash
pip install qspace-research

# With Jupyter support
pip install qspace-research[jupyter]
```

## Quick Start

### Simple Query (Natural Language)

```python
from qspace_research import ask

# Ask a quantum research question
result = ask("Can I violate Bell inequality with 4 qubits?")

# View the result
print(result)

# Plot the research progress
result.plot()

# Export for papers
print(result.export_latex())
```

### Structured Research

```python
from qspace_research import research, ResearchObjective

# Define a specific objective
result = research(
    objective="Bell violation",
    target={"metric": "chsh", "condition": "> 2.0"},
    constraints={"num_qubits": 4},
    max_iterations=30,
)

# Or use predefined objectives
from qspace_research import ResearchObjective

obj = ResearchObjective.bell_violation(num_qubits=4)
obj = ResearchObjective.ground_state_energy(molecule="H2")
obj = ResearchObjective.qaoa_optimization(problem="maxcut", num_nodes=6)
```

### Jupyter Notebook Integration

```python
from qspace_research import ask

# Results render beautifully in Jupyter
result = ask("Find ground state energy of H2 using VQE")

# Rich HTML display
result  # Just evaluate to see formatted output

# Interactive plot
result.plot()
```

## API Reference

### `ask(query, max_iterations=20, verbose=True)`

Ask a quantum research question in natural language.

**Parameters:**
- `query`: Natural language research question
- `max_iterations`: Maximum search iterations (default: 20)
- `verbose`: Print progress updates (default: True)

**Returns:** `ResearchResult`

### `research(objective, target, constraints=None, search_space=None, ...)`

Run structured quantum research with explicit objective.

**Parameters:**
- `objective`: Name/description of the research objective
- `target`: Dict with "metric" and "condition"
- `constraints`: Optional constraints dict
- `search_space`: Optional parameter search space
- `max_iterations`: Maximum iterations (default: 20)

**Returns:** `ResearchResult`

### `ResearchResult`

Container for research outcomes.

**Attributes:**
- `success`: Whether objective was achieved
- `metric_name`: Name of target metric
- `metric_value`: Best value achieved
- `hypothesis`: Winning hypothesis description
- `code`: Generated Tayni code
- `iterations`: Number of iterations

**Methods:**
- `plot()`: Visualize research progress
- `export_latex()`: Export for papers
- `to_json()`: Convert to JSON

## Requirements

- Python 3.8+
- QARS server running (default: http://localhost:8080)

## Starting the Server

```bash
cd qspace
cargo run --bin qars-server --features server
```

## License

MIT
