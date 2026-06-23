# QSpace: Guía de Uso como Espacio de Simulación Cuántica

## ¿Qué es QSpace?

**QSpace** es un **substrato cuántico virtual** implementado en Rust que simula la realidad cuántica fundamental, no simplemente circuitos o hardware. A diferencia de los simuladores tradicionales que emulan qubits y compuertas, QSpace modela el espacio de Hilbert subyacente donde los fenómenos cuánticos ocurren naturalmente. El sistema se organiza en tres capas: (1) el **Substrate** que representa el estado cuántico puro, matrices de densidad y Hamiltonianos de forma agnóstica al paradigma; (2) las **Views** que proporcionan diferentes "lentes" para interactuar con el substrato — **QubitView** para computación gate-based, **AnalogView** para evolución Hamiltoniana continua, **CVView** para variables continuas y estados Gaussianos, **TensorView** para redes tensoriales (MPS/DMRG), **FieldView** para campos cuánticos en lattice, y **GeometryView** para geometría emergente del entrelazamiento; y (3) los **Backends** que ejecutan los cálculos — Fock denso, matrices sparse, propagación Krylov/Lanczos, paralelización con Rayon, y estructura GPU. Sobre esta base se construyen capacidades avanzadas: **sistemas abiertos** (Lindblad, Bloch-Redfield, HEOM, Quantum Jump, Stochastic Schrödinger), **mitigación de errores** (ZNE, PEC, Dynamical Decoupling, Readout Mitigation), **corrección de errores cuánticos** (Repetition Code, Surface Code), **control óptimo** (GRAPE, Krotov, CRAB), **física topológica** (Kitaev Chain, Toric Code, Haldane Model), **teoría de Floquet** para sistemas periódicos, y **diferenciación automática** para optimización variacional. QSpace incluye un **CLI interactivo** (`qspace_cli`) para experimentación inmediata, un sistema de **QPUs Virtuales** que emulan hardware real (IBM Eagle/Heron con topología heavy-hex, Google Sycamore con grid, IonQ Forte con conectividad completa) incluyendo modelos de ruido realistas (T1, T2, errores de gate y readout), una **interfaz web gráfica** para diseño visual de circuitos, y una **integración con Tayni** que permite ejecutar programas Tayni sobre el substrato de QSpace. El proyecto cuenta con 207+ tests, 30+ módulos, benchmarks científicos validados contra soluciones analíticas (Jaynes-Cummings, Ising, Heisenberg), comparaciones con QuTiP e ITensor, y documentación técnica completa.

---

## Evolución Estratégica: QSpace-Emergence

QSpace está evolucionando hacia una **plataforma de exploración ontológica** que investiga si los fenómenos cuánticos pueden emerger de estructuras relacionales más fundamentales.

### 🎯 RESULTADO PRINCIPAL: Dinámicas Críticas de Diferenciación

Después de **10 experimentos sistemáticos**, QSpace ha identificado:

| Test | Resultado | Conclusión |
|------|-----------|------------|
| Topología | 4/4 ✓ | Transición independiente de topología |
| Reglas | 2/3 ✓ | Transición en reglas deterministas |
| Escala | 3/3 ✓ | Transición independiente de escala |
| **Total** | **9/10** | **Teoría parcialmente validada** |

### Hipótesis Fundamental

> **Los fenómenos cuántico-like no emergen de objetos fundamentales, sino de DINÁMICAS CRÍTICAS donde pequeñas distinciones pueden amplificarse, autoorganizarse y generar estructuras persistentes.**

### Primitivos Requeridos

Solo tres ingredientes:

1. **Un espacio de potenciales** (no diferenciados inicialmente)
2. **Interacción entre potenciales** (acoplamiento local)
3. **Un umbral crítico para amplificación** (ε ≈ 0.0075)

Todo lo demás **emerge**.

### Cadena de Emergencia

```
POTENCIAL → DIFERENCIA → AMPLIFICACIÓN → ESTRUCTURA → INFORMACIÓN → CORRELACIÓN → COHERENCIA → CUÁNTICO-LIKE
```

### Experimentos Disponibles

```bash
# Experimento 1: ¿Emergen patrones persistentes?
cargo run --example first_question --release

# Experimento 2: ¿Dónde está el punto crítico?
cargo run --example critical_point --release

# Experimento 3: Diagrama de fases completo
cargo run --example phase_diagram --release

# Experimento 4: Tests de falsificación (memoria)
cargo run --example falsification --release

# Experimento 5: Predicción vs Memoria
cargo run --example prediction_test --release

# Experimento 6: Posibilidades vs Predicción
cargo run --example possibility_test --release

# Experimento 7: Restricciones emergentes
cargo run --example emergent_test --release

# Experimento 8: Ruptura espontánea de simetría
cargo run --example symmetry_test --release

# Experimento 9: Búsqueda del punto crítico
cargo run --example critical_search --release

# Experimento 10: Stress test (destruir la teoría)
cargo run --example stress_test --release

# Experimento 11: Firmas cuánticas matemáticas
cargo run --example quantum_signatures --release

# Experimento 12: Tests decisivos (Bell, Born, Hilbert)
cargo run --example bell_born_hilbert --release

# Experimento 13: Ingrediente faltante (fases complejas + modos globales)
cargo run --example missing_ingredient --release

# Experimento 14: Estados singlete + test de Bell definitivo
cargo run --example singlet_bell --release
```

### Resultados de Experimentos 11-14

| Experimento | Resultado | Conclusión |
|-------------|-----------|------------|
| Exp 11: Firmas cuánticas | 4/4 ✓ | Interferencia, no-conmutatividad, correlaciones, geometría |
| Exp 12: Bell/Born/Hilbert | 1/4 ✗ | Solo conservación; NO viola Bell, NO Born rule |
| Exp 13: Fases + modos | Inesperado | No-factorizabilidad ✓, pero Bell DECRECE |
| Exp 14: Singlete | 2.828 ✓ | QSpace-Core SÍ viola Bell con estados propios |

**Conclusión Fundamental:**
> QSpace-Core puede simular violación de Bell con estados cuánticos explícitos.
> QSpace-Emergence NO puede producir violación de Bell desde dinámicas críticas.
> **AMPLIFICACIÓN CRÍTICA DE DIFERENCIAS ≠ ENTRELAZAMIENTO CUÁNTICO**

Ver `docs/EMERGENCE_PRINCIPLE.md` para documentación completa de los resultados.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           QSPACE-EMERGENCE                                   │
│                     (Capa Pre-Cuántica Fundacional)                         │
├─────────────────────────────────────────────────────────────────────────────┤
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐          │
│  │  Relation Graph  │  │    Resonance     │  │     Pattern      │          │
│  │     Engine       │  │     Engine       │  │   Persistence    │          │
│  └────────┬─────────┘  └────────┬─────────┘  └────────┬─────────┘          │
│           └─────────────────────┼─────────────────────┘                     │
│  ┌──────────────────┐  ┌───────┴────────┐  ┌──────────────────┐            │
│  │    Emergent      │  │   Information  │  │    Observer      │            │
│  │    Geometry      │  │   Formation    │  │    Emergence     │            │
│  └────────┬─────────┘  └───────┬────────┘  └────────┬─────────┘            │
│           └────────────────────┼────────────────────┘                       │
│                                ▼                                            │
│                    ┌───────────────────────┐                               │
│                    │   EMERGENCE BRIDGE    │                               │
│                    └───────────┬───────────┘                               │
└────────────────────────────────┼────────────────────────────────────────────┘
                                 ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│                           QSPACE-QUANTUM (Actual)                            │
│  Hilbert View │ Qubit View │ Tensor View │ Field View │ Geometry View       │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Pregunta Central de Investigación:**
> "¿Cuál es la estructura mínima de relaciones capaz de generar información, memoria, observación y comportamiento cuántico de manera espontánea?"

---

## Arquitectura del Ecosistema

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           INTERFACES DE USUARIO                              │
├─────────────┬─────────────┬─────────────┬─────────────┬────────────────────┤
│  Web GUI    │    CLI      │   Tayni     │   Python    │   REST API         │
│  (Browser)  │  (Terminal) │  (Programs) │   (PyO3)    │   (HTTP)           │
├─────────────┴─────────────┴─────────────┴─────────────┴────────────────────┤
│                           QPUs VIRTUALES                                     │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐     │
│  │IBM Eagle │  │IBM Heron │  │ Sycamore │  │IonQ Forte│  │  Custom  │     │
│  │127q HHex │  │133q HHex │  │ 53q Grid │  │ 32q Full │  │  N qubits│     │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘  └──────────┘     │
├─────────────────────────────────────────────────────────────────────────────┤
│                              VIEWS                                           │
│  ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐ ┌─────────┐  │
│  │ Qubit   │ │ Analog  │ │   CV    │ │ Tensor  │ │  Field  │ │Geometry │  │
│  │  View   │ │  View   │ │  View   │ │  View   │ │  View   │ │  View   │  │
│  └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘ └────┬────┘  │
│       └──────────┴──────────┴──────────┴──────────┴──────────┘            │
│                                   │                                         │
├───────────────────────────────────┼─────────────────────────────────────────┤
│                          QUANTUM SUBSTRATE                                   │
│                    (Hilbert Space, States, Operators)                       │
├───────────────────────────────────┼─────────────────────────────────────────┤
│                              BACKENDS                                        │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐        │
│  │  Fock  │ │ Sparse │ │ Krylov │ │  MPS   │ │  GPU   │ │Parallel│        │
│  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘ └────────┘        │
├─────────────────────────────────────────────────────────────────────────────┤
│                         PHYSICS MODULES                                      │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐         │
│  │ Lindblad │ │   QEC    │ │ Optimal  │ │ Floquet  │ │Topologic │         │
│  │ B-R/HEOM │ │Rep/Surf  │ │ Control  │ │  Theory  │ │  States  │         │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────┘         │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Resumen

QSpace es un **substrato cuántico virtual** que permite simular y experimentar con sistemas cuánticos. Funciona como un "mundo virtual cuántico" donde puedes:

- Crear y manipular estados cuánticos
- Ejecutar circuitos y algoritmos
- Simular decoherencia y ruido
- Probar diseños de QPU virtuales
- Validar algoritmos antes de hardware real

---

## Formas de Conectarse a QSpace

### 1. CLI Interactivo (Listo para usar)

```bash
# Desde el directorio qspace-core
cargo run --bin qspace_cli -- --qubits 5

# Ejemplo de sesión:
qspace[5q]> h 0
H applied to qubit 0

qspace[5q]> cnot 0 1
CNOT applied: control=0, target=1

qspace[5q]> probs
Probabilities:
  |00000⟩: 0.5000 ████████████████████
  |00011⟩: 0.5000 ████████████████████

qspace[5q]> bell
Created Bell state: (|00⟩ + |11⟩)/√2

qspace[5q]> ghz
Created 5-qubit GHZ state

qspace[5q]> measure
Measurement result: |00000⟩
```

### 2. Como Biblioteca Rust (Programático)

```rust
use qspace_core::views::qubit::{QubitView, Gate};
use qspace_core::views::analog::AnalogView;
use qspace_core::physics::LindbladSolver;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // === SIMULACIÓN DE QPU VIRTUAL ===
    
    // Crear espacio de 5 qubits
    let mut qpu = QubitView::new(5)?;
    
    // Ejecutar circuito
    qpu.apply(Gate::H, 0)?;           // Hadamard en qubit 0
    qpu.apply2(Gate::CNOT, 0, 1)?;    // CNOT 0->1
    qpu.apply(Gate::Rz(0.5), 2)?;     // Rotación Z
    
    // Ver estado
    let probs = qpu.probabilities();
    println!("Probabilidades: {:?}", probs);
    
    // Medir
    let result = qpu.measure_all()?;
    println!("Resultado: {:?}", result);
    
    Ok(())
}
```

### 3. Simulación con Ruido (Sistemas Abiertos)

```rust
use qspace_core::physics::{LindbladSolver, LindbladConfig};
use qspace_core::substrate::{QuantumSubstrate, HilbertSpace};
use ndarray::Array2;
use num_complex::Complex64;

fn simulate_noisy_qubit() {
    // Configurar decoherencia
    let config = LindbladConfig {
        dt: 0.01,
        t1: 50.0,  // Tiempo de relajación (μs)
        t2: 30.0,  // Tiempo de desfase (μs)
        temperature: 0.02,  // ~20 mK
    };
    
    // Crear solver
    let mut solver = LindbladSolver::new(config);
    
    // Hamiltoniano del sistema (qubit con frecuencia ω)
    let omega = 5.0;  // GHz
    let h = Array2::from_diag(&[
        Complex64::new(0.0, 0.0),
        Complex64::new(omega, 0.0),
    ]);
    
    // Operadores de colapso (relajación)
    let sigma_minus = Array2::from_shape_vec((2, 2), vec![
        Complex64::new(0.0, 0.0), Complex64::new(1.0, 0.0),
        Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0),
    ]).unwrap();
    
    // Evolucionar con decoherencia
    // solver.evolve(&mut rho, &h, &[sigma_minus], total_time);
}
```

### 4. Tensor Networks para Sistemas Grandes

```rust
use qspace_core::views::tensor::TensorView;
use qspace_core::backends::dmrg::DMRGSolver;

fn simulate_large_system() {
    // Para sistemas de 100+ qubits, usar MPS
    let mut tensor_view = TensorView::new(100, 2).unwrap();
    
    // Aplicar gates locales
    tensor_view.apply_local_gate(0, &hadamard_matrix()).unwrap();
    
    // DMRG para encontrar estado base
    let dmrg = DMRGSolver::new(/* config */);
    // let ground_state = dmrg.find_ground_state(&hamiltonian);
}
```

---

## Arquitectura de Conexión

```
┌─────────────────────────────────────────────────────────────┐
│                    APLICACIONES                              │
├─────────────┬─────────────┬─────────────┬──────────────────┤
│   Python    │    REST     │    CLI      │   Rust Direct    │
│  (PyO3)     │   (HTTP)    │ (Terminal)  │   (Library)      │
├─────────────┴─────────────┴─────────────┴──────────────────┤
│                    QSPACE CORE (Rust)                       │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐       │
│  │ Qubit   │  │ Analog  │  │ Tensor  │  │  CV     │       │
│  │ View    │  │ View    │  │ View    │  │ View    │       │
│  └────┬────┘  └────┬────┘  └────┬────┘  └────┬────┘       │
│       └────────────┴────────────┴────────────┘             │
│                         │                                   │
│              ┌──────────┴──────────┐                       │
│              │   QUANTUM SUBSTRATE  │                       │
│              │   (Estado Cuántico)  │                       │
│              └──────────────────────┘                       │
├─────────────────────────────────────────────────────────────┤
│                      BACKENDS                               │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐   │
│  │  Fock  │ │ Sparse │ │ Krylov │ │  MPS   │ │  GPU   │   │
│  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘   │
└─────────────────────────────────────────────────────────────┘
```

---

## Casos de Uso

### 1. Prototipado de Algoritmos Cuánticos

```rust
// Implementar VQE
use qspace_core::backends::external::hybrid::HybridExecutor;

let executor = HybridExecutor::new();
let result = executor.vqe(
    &hamiltonian,
    &ansatz_circuit,
    initial_params,
)?;
println!("Energía mínima: {}", result.energy);
```

**Ejemplos ejecutables:**

```bash
# VQE para molécula H2
cargo run --example vqe_h2 --release -p qspace-core

# QAOA para MaxCut
cargo run --example qaoa_maxcut --release -p qspace-core
```

### 2. Diseño de QPU Virtual

```rust
// Definir topología de QPU
use qspace_core::devices::TransmonDevice;

let device = TransmonDevice::new()
    .with_qubits(5)
    .with_connectivity(vec![
        (0, 1), (1, 2), (2, 3), (3, 4), (0, 4)  // Anillo
    ])
    .with_t1(50.0)
    .with_t2(30.0);

// Simular circuito en esta QPU
let result = device.run_circuit(&circuit)?;
```

### 3. Validación de Corrección de Errores

```rust
use qspace_core::physics::qec::{RepetitionCode, SurfaceCode};

// Código de repetición
let code = RepetitionCode::new(3);
let logical_state = code.encode(&physical_state)?;

// Introducir errores
let noisy_state = apply_noise(&logical_state, error_rate);

// Detectar y corregir
let syndrome = code.measure_syndrome(&noisy_state);
let corrected = code.correct(&noisy_state, &syndrome)?;
```

### 4. Simulación de Física Cuántica

```rust
use qspace_core::physics::floquet::FloquetSolver;

// Sistema periódicamente driven
let solver = FloquetSolver::new(FloquetConfig {
    period: 1.0,
    n_harmonics: 10,
});

let quasienergies = solver.compute_quasienergies(&h_static, &h_drive)?;
```

---

## Comandos CLI Disponibles

| Comando | Descripción |
|---------|-------------|
| `h <q>` | Hadamard en qubit q |
| `x <q>` | Pauli-X (NOT) |
| `y <q>` | Pauli-Y |
| `z <q>` | Pauli-Z |
| `rx <q> <θ>` | Rotación X |
| `ry <q> <θ>` | Rotación Y |
| `rz <q> <θ>` | Rotación Z |
| `cnot <c> <t>` | CNOT |
| `cz <q1> <q2>` | Controlled-Z |
| `swap <q1> <q2>` | SWAP |
| `bell` | Crear estado Bell |
| `ghz` | Crear estado GHZ |
| `state` | Ver vector de estado |
| `probs` | Ver probabilidades |
| `measure` | Medir todos los qubits |
| `reset` | Reiniciar a \|0...0⟩ |
| `info` | Información de sesión |
| `help` | Ayuda |

---

## Próximos Pasos (Roadmap)

1. **Python Bindings (PyO3)** - Para integración con ecosistema Python
2. **API REST** - Para acceso remoto y microservicios
3. **WebAssembly** - Para simulación en navegador
4. **Integración con Hardware Real** - IBM Quantum, Amazon Braket

---

## QPUs Virtuales

QSpace permite crear QPUs virtuales que emulan hardware real:

```rust
use qspace_core::virtual_qpu::{VirtualQPU, QPUExecutor, Topology, NoiseModel};

// QPUs predefinidas
let ibm = VirtualQPU::ibm_eagle();      // 127 qubits, heavy-hex
let google = VirtualQPU::google_sycamore(); // 53 qubits, grid
let ionq = VirtualQPU::ionq_forte();    // 32 qubits, full connectivity

// QPU personalizada
let custom = VirtualQPU::new("My QPU", 10)
    .with_topology(Topology::Ring)
    .with_noise(NoiseModel::uniform(10, 50.0, 30.0, 0.002, 0.01));

// Ejecutar circuito
let mut exec = QPUExecutor::new(custom)?;
exec.apply(Gate::H, 0)?;
exec.apply2(Gate::CNOT, 0, 1)?;  // Verifica conectividad!
let result = exec.measure_all()?;
```

### QPUs Disponibles

| QPU | Qubits | Topología | T1 | T2 | Gate Error |
|-----|--------|-----------|----|----|------------|
| IBM Eagle | 127 | Heavy-Hex | 100μs | 80μs | 0.1% |
| IBM Heron | 133 | Heavy-Hex | 200μs | 150μs | 0.05% |
| Google Sycamore | 53 | Grid | 15μs | 20μs | 0.5% |
| IonQ Forte | 32 | Full | 1000μs | 500μs | 0.01% |

---

## Integración con Tayni

QSpace puede servir como backend para ejecutar programas Tayni:

```rust
use tayni_core::quantum::qspace_backend::{QSpaceBackend, QSpaceConfig, QSpaceGate};

// Crear QPU virtual con perfil IBM
let config = QSpaceConfig::ibm_eagle_profile();
let mut qpu = QSpaceBackend::new(config)?;

// Ejecutar circuito Tayni
qpu.apply_gate(QSpaceGate::H, 0)?;
qpu.apply_gate2(QSpaceGate::CNOT, 0, 1)?;

// Medir
let result = qpu.measure_all()?;
```

Ver `tayni-core/docs/QSPACE_INTEGRATION.md` para documentación completa.

---

## Ejemplo Completo: Algoritmo de Grover

```rust
use qspace_core::views::qubit::{QubitView, Gate};

fn grover_search(n_qubits: usize, target: usize) -> Result<usize, Box<dyn std::error::Error>> {
    let mut qpu = QubitView::new(n_qubits)?;
    
    // 1. Superposición inicial
    for q in 0..n_qubits {
        qpu.apply(Gate::H, q)?;
    }
    
    // 2. Iteraciones de Grover
    let iterations = ((std::f64::consts::PI / 4.0) * (2.0_f64.powi(n_qubits as i32)).sqrt()) as usize;
    
    for _ in 0..iterations {
        // Oracle (marcar target)
        // ... implementar oracle ...
        
        // Difusión
        for q in 0..n_qubits {
            qpu.apply(Gate::H, q)?;
            qpu.apply(Gate::X, q)?;
        }
        // Multi-controlled Z
        // ...
        for q in 0..n_qubits {
            qpu.apply(Gate::X, q)?;
            qpu.apply(Gate::H, q)?;
        }
    }
    
    // 3. Medir
    let result = qpu.measure_all()?;
    let measured: usize = result.iter().enumerate()
        .map(|(i, &b)| (b as usize) << i)
        .sum();
    
    Ok(measured)
}
```
