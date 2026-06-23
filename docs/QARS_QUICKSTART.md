# QARS: Sistema de Investigación Cuántica Autónoma

## Para Científicos

QARS (QSpace Autonomous Research System) es un sistema que automatiza la experimentación cuántica:

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│  OBJETIVO   │────▶│  GENERADOR  │────▶│  EJECUTOR   │
│ (Científico)│     │  (IA/Tayni) │     │  (QSpace)   │
└─────────────┘     └─────────────┘     └─────────────┘
       ▲                                       │
       │                                       │
       │            ┌─────────────┐            │
       └────────────│  EVALUADOR  │◀───────────┘
                    │ (Resultados)│
                    └─────────────┘
```

## Uso Rápido

### 1. Definir Objetivo (YAML)

```yaml
# mi_investigacion.yaml
name: "Buscar Violación de Bell"
description: "Encontrar configuraciones que violen S > 2"

target:
  metric: "chsh_parameter"
  condition: "> 2.0"
  ideal: 2.828

constraints:
  max_iterations: 100
  max_qubits: 4

search_space:
  - name: "circuit_type"
    values: ["bell", "singlet", "ghz"]
  - name: "epsilon"
    range: [0.001, 0.1]
    scale: "log"
```

### 2. Ejecutar

```bash
# Desde línea de comandos
cargo run --example bell_research --release -p qspace-research

# O programáticamente en Rust
let objective = ResearchObjective::from_yaml(&yaml)?;
let research = AutonomousResearch::new(objective);
let result = research.run().await;
```

### 3. Ver Resultados

```
╔══════════════════════════════════════════════════════════════════╗
║     QARS: Autonomous Quantum Research Session                    ║
║     Objective: Buscar Violación de Bell                          ║
╚══════════════════════════════════════════════════════════════════╝

[Iteration 1/100]
  Hypothesis: "Testing: circuit_type=bell"
  Executing on QSpace...
  Result: chsh_parameter = 1.8500
  Status: NOT MET

[Iteration 2/100]
  Hypothesis: "Testing: circuit_type=singlet"
  Executing on QSpace...
  Result: chsh_parameter = 2.8284
  Status: ★★★ TARGET MET ★★★

═══════════════════════════════════════════════════════════════════
RESEARCH COMPLETE
═══════════════════════════════════════════════════════════════════

SUCCESS after 2 iterations.
Solution: Testing: circuit_type=singlet
Metric: 2.8284
```

## Ejemplos de Objetivos de Investigación

### Violación de Bell
```yaml
target:
  metric: "chsh_parameter"
  condition: "> 2.0"
```

### Fidelidad de Estado
```yaml
target:
  metric: "fidelity"
  condition: "> 0.99"
```

### Minimizar Error
```yaml
target:
  metric: "error_rate"
  condition: "< 0.01"
```

### Encontrar Punto Crítico
```yaml
target:
  metric: "correlation_length"
  condition: "> 100"
search_space:
  - name: "epsilon"
    range: [0.001, 0.1]
    scale: "log"
```

## Integración con IA

QARS puede usar LLMs para generar hipótesis más inteligentes:

```rust
// Con OpenAI
let generator = LLMGenerator::new("gpt-4")
    .with_api_key(&api_key);

let research = AutonomousResearch::new(objective)
    .with_generator(generator);
```

El LLM:
1. Analiza el historial de experimentos
2. Propone nuevas hipótesis basadas en patrones
3. Genera código Tayni optimizado
4. Aprende de los resultados

## Salidas

QARS genera:
- `results.json` - Datos estructurados
- `report.md` - Reporte legible
- `convergence.png` - Gráfico de progreso
- `hypothesis_tree.html` - Árbol de hipótesis exploradas

## Próximos Pasos

1. **Integración completa con Tayni** - Compilación y ejecución real
2. **API de LLM** - Conexión con OpenAI/Anthropic
3. **Interfaz web** - Dashboard para monitoreo
4. **Jupyter** - Integración con notebooks
