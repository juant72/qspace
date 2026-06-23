# QARS - Sistema de Investigación Cuántica Autónoma

## Visión General

QARS (QSpace Autonomous Research System) es un sistema que permite a científicos realizar investigación cuántica de forma autónoma usando IA. El científico describe su objetivo en lenguaje natural, y QARS:

1. **Interpreta** la solicitud usando IA
2. **Genera hipótesis** sistemáticamente
3. **Produce código Tayni** para cada experimento
4. **Ejecuta** en QSpace
5. **Analiza** resultados
6. **Itera** hasta encontrar solución o agotar opciones

## Interfaces Disponibles

### 1. Jupyter Notebook (Python)

La interfaz más natural para científicos:

```python
from qspace_research import ask, research

# Consulta simple en lenguaje natural
result = ask("¿Puedo violar la desigualdad de Bell con 4 qubits?")
print(result)
result.plot()

# Investigación estructurada
result = research(
    objective="Bell violation",
    target={"metric": "chsh", "condition": "> 2.0"},
    constraints={"num_qubits": 4},
    max_iterations=30,
)

# Exportar para papers
print(result.export_latex())
```

**Instalación:**
```bash
cd qspace/qspace-research/python
pip install -e ".[jupyter]"
```

### 2. Web Chat

Interfaz visual en el navegador:

```bash
# Iniciar servidor
cd qspace
cargo run --bin qars-server --features server

# Abrir http://localhost:8080
```

Características:
- Chat en lenguaje natural
- Progreso en tiempo real
- Visualización de métricas
- Ejemplos predefinidos

### 3. API REST

Para integración programática:

```bash
# Interpretar consulta
curl -X POST http://localhost:8080/api/interpret \
  -H "Content-Type: application/json" \
  -d '{"query": "Can I violate Bell inequality?"}'

# Iniciar investigación
curl -X POST http://localhost:8080/api/research \
  -H "Content-Type: application/json" \
  -d '{"query": "Find ground state energy of H2"}'

# Consultar estado
curl http://localhost:8080/api/research/{session_id}

# Stream de progreso (SSE)
curl http://localhost:8080/api/research/{session_id}/stream
```

## Configuración de LLM

QARS puede usar diferentes proveedores de LLM para interpretación inteligente:

### OpenAI
```bash
export OPENAI_API_KEY="sk-..."
export OPENAI_MODEL="gpt-4"  # opcional
```

### Anthropic (Claude)
```bash
export ANTHROPIC_API_KEY="sk-ant-..."
export ANTHROPIC_MODEL="claude-3-sonnet-20240229"  # opcional
```

### Modelo Local
```bash
export LOCAL_LLM_ENDPOINT="http://localhost:11434/api/generate"
```

## Ejemplos de Consultas

### Violación de Bell
```
"¿Puedo violar la desigualdad de Bell con un estado singlete?"
"What configuration maximizes CHSH parameter?"
"Test Bell inequality with 4 qubits in ring topology"
```

### VQE / Energía
```
"Find ground state energy of H2 molecule"
"Optimiza la energía del estado base usando VQE"
"What ansatz works best for LiH?"
```

### QAOA / Optimización
```
"Solve MaxCut on a 6-node graph using QAOA"
"Optimize traveling salesman with 5 cities"
"Find best QAOA parameters for graph coloring"
```

### Corrección de Errores
```
"How does noise affect Bell violation?"
"Test error correction with T1=50μs"
"Compare fidelity with and without error mitigation"
```

## Arquitectura

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         INTERFACES                                       │
├─────────────┬─────────────┬─────────────┬─────────────────────────────────┤
│  Jupyter    │  Web Chat   │    CLI      │         API REST               │
│  Notebook   │  (Browser)  │ (Terminal)  │      (Programmatic)            │
└──────┬──────┴──────┬──────┴──────┬──────┴──────────────┬─────────────────┘
       │             │             │                     │
       └─────────────┴─────────────┴─────────────────────┘
                              │
                    ┌─────────▼─────────┐
                    │   QARS Engine     │
                    │                   │
                    │  ┌─────────────┐  │
                    │  │ Interpreter │◀─┼── LLM (GPT/Claude)
                    │  └──────┬──────┘  │
                    │         │         │
                    │  ┌──────▼──────┐  │
                    │  │  Hypothesis │  │
                    │  │  Generator  │  │
                    │  └──────┬──────┘  │
                    │         │         │
                    │  ┌──────▼──────┐  │
                    │  │    Code     │  │
                    │  │  Generator  │──┼── Tayni
                    │  └──────┬──────┘  │
                    │         │         │
                    │  ┌──────▼──────┐  │
                    │  │  Executor   │──┼── QSpace
                    │  └──────┬──────┘  │
                    │         │         │
                    │  ┌──────▼──────┐  │
                    │  │  Analyzer   │  │
                    │  └──────┬──────┘  │
                    │         │         │
                    │  ┌──────▼──────┐  │
                    │  │  Decision   │  │
                    │  │   Engine    │  │
                    │  └─────────────┘  │
                    └───────────────────┘
```

## Definir Objetivos Personalizados

### YAML
```yaml
name: "Custom Bell Test"
description: "Test Bell violation with specific constraints"
target:
  metric: "chsh"
  condition: "> 2.0"
  ideal: 2.828
constraints:
  max_iterations: 50
  max_qubits: 4
  timeout_seconds: 120
search_space:
  - name: state_type
    values: ["singlet", "triplet", "bell_phi"]
  - name: noise_level
    range: [0.0, 0.1]
    scale: linear
initial_hypothesis: "Singlet state with optimal angles"
```

### Python
```python
from qspace_research import ResearchObjective

obj = ResearchObjective(
    name="Custom Research",
    description="My custom quantum experiment",
    target={"metric": "fidelity", "condition": "> 0.99"},
    constraints={"num_qubits": 6},
    search_space={
        "depth": ["1", "2", "3", "4"],
        "ansatz": ["hea", "uccsd"],
    },
)
```

## Próximos Pasos

- [ ] Integración completa con compilador Tayni
- [ ] Dashboard web para monitoreo de sesiones
- [ ] Exportación automática a papers (LaTeX)
- [ ] Integración con hardware cuántico real
- [ ] Colaboración multi-usuario
