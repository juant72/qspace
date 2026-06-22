# QSpace: Arquitectura del Sistema

> **Documento de Diseño Técnico v0.1**  
> Fecha: Junio 2026  
> Estado: Draft

---

## 1. Visión General

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                           QSPACE SYSTEM ARCHITECTURE                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                              │
│  ┌─────────────┐     ┌─────────────┐     ┌─────────────┐                   │
│  │   QWDL      │────▶│   Parser    │────▶│     IR      │                   │
│  │   Source    │     │   (pest)    │     │   (AST)     │                   │
│  └─────────────┘     └─────────────┘     └─────────────┘                   │
│                                                 │                            │
│                                                 ▼                            │
│                                          ┌─────────────┐                    │
│                                          │  Analyzer   │                    │
│                                          │  - Hilbert  │                    │
│                                          │  - Cost     │                    │
│                                          │  - Backend  │                    │
│                                          └─────────────┘                    │
│                                                 │                            │
│                     ┌───────────────────────────┼───────────────────────┐   │
│                     ▼                           ▼                       ▼   │
│              ┌─────────────┐             ┌─────────────┐         ┌─────────┐│
│              │  Gaussian   │             │    Fock     │         │   MPS   ││
│              │  Backend    │             │   Backend   │         │ Backend ││
│              └─────────────┘             └─────────────┘         └─────────┘│
│                     │                           │                       │   │
│                     └───────────────────────────┼───────────────────────┘   │
│                                                 ▼                            │
│                                          ┌─────────────┐                    │
│                                          │   Physics   │                    │
│                                          │   Engine    │                    │
│                                          └─────────────┘                    │
│                                                 │                            │
│                          ┌──────────────────────┼──────────────────────┐    │
│                          ▼                      ▼                      ▼    │
│                   ┌─────────────┐        ┌─────────────┐        ┌─────────┐ │
│                   │ Visualizer  │        │   TAYNI     │        │   API   │ │
│                   │  (WebGPU)   │        │ Integration │        │  (REST) │ │
│                   └─────────────┘        └─────────────┘        └─────────┘ │
│                                                                              │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Módulos del Sistema

### 2.1 Estructura de Crates

```
qspace/
├── Cargo.toml                 # Workspace
├── qspace-core/               # Core library
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── ir/                # Intermediate Representation
│       ├── backends/          # Simulation backends
│       ├── physics/           # Physics engine
│       └── devices/           # Hardware plugins
├── qspace-parser/             # QWDL parser
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── grammar.pest       # PEG grammar
│       └── ast.rs
├── qspace-viz/                # Visualization (WASM)
│   ├── Cargo.toml
│   └── src/
├── qspace-cli/                # Command line interface
│   ├── Cargo.toml
│   └── src/
└── qspace-tayni/              # TAYNI integration
    ├── Cargo.toml
    └── src/
```

### 2.2 Dependencias Principales

```toml
# qspace-core/Cargo.toml
[dependencies]
# Álgebra lineal
nalgebra = "0.33"
num-complex = "0.4"

# Tensores
ndarray = "0.16"

# Paralelismo
rayon = "1.10"

# Serialización
serde = { version = "1.0", features = ["derive"] }

# Opcional: GPU
wgpu = { version = "24", optional = true }

[features]
default = []
gpu = ["wgpu"]
wasm = ["wasm-bindgen"]
```

---

## 3. Intermediate Representation (IR)

### 3.1 Estructuras de Datos

```rust
// qspace-core/src/ir/mod.rs

/// Un espacio cuántico completo
pub struct QSpace {
    pub name: String,
    pub modes: Vec<Mode>,
    pub couplings: Vec<Coupling>,
    pub environment: Option<Environment>,
    pub devices: Vec<Device>,
    pub initial_state: Option<InitialState>,
    pub evolution: Option<Evolution>,
    pub observables: Vec<Observable>,
}

/// Modo cuántico
pub enum Mode {
    Bosonic {
        name: String,
        cutoff: usize,
        frequency: Frequency,
    },
    Spin {
        name: String,
        spin: Rational,  // 1/2, 1, 3/2, etc.
        frequency: Frequency,
    },
    Fermionic {
        name: String,
        sites: usize,
    },
}

/// Acoplamiento entre modos
pub struct Coupling {
    pub coupling_type: CouplingType,
    pub modes: Vec<String>,
    pub strength: Frequency,
    pub parameters: HashMap<String, Value>,
}

pub enum CouplingType {
    Dipole,
    Dispersive,
    Hopping,
    Kerr,
    CrossKerr,
    Heisenberg,
    Ising,
    Forster,
    Custom(String),
}

/// Ambiente (decoherencia)
pub struct Environment {
    pub baths: Vec<Bath>,
}

pub struct Bath {
    pub mode: String,
    pub bath_type: BathType,
}

pub enum BathType {
    Thermal { n_th: f64, kappa: Frequency },
    Decay { gamma: Frequency },
    Dephasing { gamma_phi: Frequency },
    PhononBath { spectral: SpectralDensity, lambda: Frequency, gamma: Frequency, temperature: Temperature },
}
```

### 3.2 Análisis del Espacio de Hilbert

```rust
// qspace-core/src/ir/analyzer.rs

pub struct HilbertAnalysis {
    pub total_dimension: usize,
    pub mode_dimensions: Vec<(String, usize)>,
    pub estimated_memory: ByteSize,
    pub recommended_backend: BackendType,
    pub warnings: Vec<Warning>,
}

impl QSpace {
    pub fn analyze(&self) -> HilbertAnalysis {
        let mut total_dim = 1usize;
        let mut mode_dims = Vec::new();
        
        for mode in &self.modes {
            let dim = match mode {
                Mode::Bosonic { cutoff, .. } => *cutoff,
                Mode::Spin { spin, .. } => (2.0 * spin.to_f64() + 1.0) as usize,
                Mode::Fermionic { sites, .. } => 2usize.pow(*sites as u32),
            };
            mode_dims.push((mode.name().to_string(), dim));
            total_dim = total_dim.saturating_mul(dim);
        }
        
        let memory = total_dim * 16; // Complex<f64> = 16 bytes
        
        let backend = self.select_backend(total_dim, &mode_dims);
        let warnings = self.check_limits(total_dim);
        
        HilbertAnalysis {
            total_dimension: total_dim,
            mode_dimensions: mode_dims,
            estimated_memory: ByteSize::b(memory as u64),
            recommended_backend: backend,
            warnings,
        }
    }
}
```

---

## 4. Backends de Simulación

### 4.1 Trait Común

```rust
// qspace-core/src/backends/mod.rs

pub trait SimulationBackend {
    /// Inicializa el estado
    fn initialize(&mut self, initial: &InitialState) -> Result<()>;
    
    /// Evoluciona el estado por dt
    fn step(&mut self, dt: f64) -> Result<()>;
    
    /// Calcula un observable
    fn observe(&self, observable: &Observable) -> Result<ObservableValue>;
    
    /// Obtiene el estado actual (si es posible)
    fn get_state(&self) -> Option<&QuantumState>;
    
    /// Información del backend
    fn info(&self) -> BackendInfo;
}

pub enum QuantumState {
    StateVector(Array1<Complex64>),
    DensityMatrix(Array2<Complex64>),
    Gaussian(GaussianState),
    MPS(MPSState),
}
```

### 4.2 Backend Gaussiano

Para estados Gaussianos (coherentes, squeezed, térmicos) sin no-linealidades.

```rust
// qspace-core/src/backends/gaussian.rs

pub struct GaussianBackend {
    n_modes: usize,
    /// Vector de medias <a_i>
    means: Array1<Complex64>,
    /// Matriz de covarianza
    covariance: Array2<f64>,
    /// Hamiltoniano cuadrático
    hamiltonian: QuadraticHamiltonian,
    /// Lindblad operators
    lindblad: Vec<LindbladOperator>,
}

impl GaussianBackend {
    pub fn new(space: &QSpace) -> Result<Self> {
        // Verificar que el espacio es Gaussiano
        if !space.is_gaussian() {
            return Err(Error::NonGaussian);
        }
        // ...
    }
}

impl SimulationBackend for GaussianBackend {
    fn step(&mut self, dt: f64) -> Result<()> {
        // Evolución de medias: d<a>/dt = -i[H, a] + L[a]
        // Evolución de covarianza: dσ/dt = Aσ + σA^T + D
        // Complejidad: O(N²) por paso
        Ok(())
    }
}
```

### 4.3 Backend Fock (Exacto)

Para sistemas pequeños, simulación exacta.

```rust
// qspace-core/src/backends/fock.rs

pub struct FockBackend {
    /// Dimensión total del espacio de Hilbert
    dimension: usize,
    /// Estado: vector o matriz densidad
    state: FockState,
    /// Hamiltoniano como matriz sparse
    hamiltonian: CsrMatrix<Complex64>,
    /// Operadores de Lindblad
    lindblad_ops: Vec<CsrMatrix<Complex64>>,
}

pub enum FockState {
    Pure(Array1<Complex64>),
    Mixed(Array2<Complex64>),
}

impl SimulationBackend for FockBackend {
    fn step(&mut self, dt: f64) -> Result<()> {
        match &mut self.state {
            FockState::Pure(psi) => {
                // Schrödinger: |ψ(t+dt)⟩ = exp(-iHdt)|ψ(t)⟩
                // Usar Runge-Kutta o exponencial de matriz
            }
            FockState::Mixed(rho) => {
                // Lindblad: dρ/dt = -i[H,ρ] + Σ L_k ρ L_k† - ½{L_k†L_k, ρ}
            }
        }
        Ok(())
    }
}
```

### 4.4 Backend MPS (Tensor Network)

Para sistemas 1D con entrelazamiento limitado.

```rust
// qspace-core/src/backends/mps.rs

pub struct MPSBackend {
    /// Tensores del MPS
    tensors: Vec<Array3<Complex64>>,
    /// Dimensión de bond máxima
    max_bond_dim: usize,
    /// Tolerancia de truncación
    truncation_tol: f64,
}

impl SimulationBackend for MPSBackend {
    fn step(&mut self, dt: f64) -> Result<()> {
        // TEBD (Time-Evolving Block Decimation)
        // o TDVP (Time-Dependent Variational Principle)
        Ok(())
    }
}
```

---

## 5. Motor de Física

### 5.1 Construcción de Hamiltonianos

```rust
// qspace-core/src/physics/hamiltonian.rs

pub struct HamiltonianBuilder {
    terms: Vec<HamiltonianTerm>,
}

pub enum HamiltonianTerm {
    /// ω a†a (energía de modo)
    ModeEnergy { mode: usize, frequency: f64 },
    /// g (a†b + ab†) (hopping/beam-splitter)
    Hopping { mode_a: usize, mode_b: usize, strength: f64 },
    /// g (a†σ⁻ + aσ⁺) (Jaynes-Cummings)
    JaynesCummings { bosonic: usize, spin: usize, strength: f64 },
    /// K a†a†aa (Kerr)
    Kerr { mode: usize, strength: f64 },
    /// χ a†a b†b (cross-Kerr)
    CrossKerr { mode_a: usize, mode_b: usize, strength: f64 },
    /// J σ·σ (Heisenberg)
    Heisenberg { spin_a: usize, spin_b: usize, jx: f64, jy: f64, jz: f64 },
}

impl HamiltonianBuilder {
    pub fn from_qspace(space: &QSpace) -> Self {
        let mut builder = Self { terms: Vec::new() };
        
        // Agregar energías de modos
        for (i, mode) in space.modes.iter().enumerate() {
            builder.terms.push(HamiltonianTerm::ModeEnergy {
                mode: i,
                frequency: mode.frequency().to_hz(),
            });
        }
        
        // Agregar acoplamientos
        for coupling in &space.couplings {
            builder.add_coupling(coupling, space);
        }
        
        builder
    }
    
    pub fn build_matrix(&self, dims: &[usize]) -> CsrMatrix<Complex64> {
        // Construir matriz sparse del Hamiltoniano
        todo!()
    }
}
```

### 5.2 Operadores de Lindblad

```rust
// qspace-core/src/physics/lindblad.rs

pub struct LindbladSolver {
    hamiltonian: CsrMatrix<Complex64>,
    jump_operators: Vec<JumpOperator>,
}

pub struct JumpOperator {
    operator: CsrMatrix<Complex64>,
    rate: f64,
}

impl LindbladSolver {
    pub fn from_environment(env: &Environment, space: &QSpace) -> Self {
        let mut jumps = Vec::new();
        
        for bath in &env.baths {
            match &bath.bath_type {
                BathType::Thermal { n_th, kappa } => {
                    // Pérdida: sqrt(kappa * (n_th + 1)) * a
                    // Ganancia: sqrt(kappa * n_th) * a†
                    jumps.push(JumpOperator {
                        operator: annihilation_op(bath.mode_index) * (kappa * (n_th + 1.0)).sqrt(),
                        rate: 1.0,
                    });
                    if *n_th > 0.0 {
                        jumps.push(JumpOperator {
                            operator: creation_op(bath.mode_index) * (kappa * n_th).sqrt(),
                            rate: 1.0,
                        });
                    }
                }
                BathType::Decay { gamma } => {
                    // sqrt(gamma) * σ⁻
                    jumps.push(JumpOperator {
                        operator: sigma_minus(bath.mode_index) * gamma.sqrt(),
                        rate: 1.0,
                    });
                }
                // ... otros tipos
            }
        }
        
        Self { hamiltonian: todo!(), jump_operators: jumps }
    }
    
    /// dρ/dt = -i[H,ρ] + Σ γ_k (L_k ρ L_k† - ½{L_k†L_k, ρ})
    pub fn derivative(&self, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let mut drho = Array2::zeros(rho.dim());
        
        // Término unitario: -i[H, ρ]
        let comm = &self.hamiltonian.dot(rho) - &rho.dot(&self.hamiltonian);
        drho = drho - Complex64::i() * comm;
        
        // Términos de Lindblad
        for jump in &self.jump_operators {
            let l = &jump.operator;
            let l_dag = l.adjoint();
            let l_dag_l = l_dag.dot(l);
            
            // L ρ L†
            drho = drho + l.dot(rho).dot(&l_dag);
            // -½ {L†L, ρ}
            drho = drho - 0.5 * (&l_dag_l.dot(rho) + &rho.dot(&l_dag_l));
        }
        
        drho
    }
}
```

---

## 6. Hardware Virtual (Devices)

### 6.1 Trait de Dispositivo

```rust
// qspace-core/src/devices/mod.rs

pub trait QuantumDevice {
    /// Tipo de dispositivo
    fn device_type(&self) -> &str;
    
    /// Calcula propiedades emergentes del sustrato
    fn compute_properties(&self, substrate: &SubstrateInfo) -> DeviceProperties;
    
    /// Genera el Hamiltoniano del dispositivo
    fn hamiltonian_terms(&self) -> Vec<HamiltonianTerm>;
    
    /// Genera operadores de Lindblad intrínsecos
    fn intrinsic_decoherence(&self) -> Vec<JumpOperator>;
}

pub struct DeviceProperties {
    pub frequency: Option<Frequency>,
    pub anharmonicity: Option<Frequency>,
    pub t1: Option<Duration>,
    pub t2: Option<Duration>,
    pub dispersive_shift: Option<Frequency>,
}

pub struct SubstrateInfo {
    pub mode_frequency: Frequency,
    pub mode_loss: Frequency,
    pub thermal_photons: f64,
    pub temperature: Temperature,
}
```

### 6.2 Transmon Qubit

```rust
// qspace-core/src/devices/transmon.rs

pub struct TransmonDevice {
    pub ec: Frequency,      // Energía de carga
    pub ej: Frequency,      // Energía Josephson
    pub coupling: Frequency, // Acoplamiento al resonador
    pub coupled_mode: usize,
}

impl QuantumDevice for TransmonDevice {
    fn compute_properties(&self, substrate: &SubstrateInfo) -> DeviceProperties {
        let ej = self.ej.to_hz();
        let ec = self.ec.to_hz();
        
        // Frecuencia del transmon: ω ≈ √(8 Ej Ec) - Ec
        let freq = (8.0 * ej * ec).sqrt() - ec;
        
        // Anharmonicidad: α ≈ -Ec
        let anharmonicity = -ec;
        
        // Detuning con el resonador
        let delta = freq - substrate.mode_frequency.to_hz();
        
        // Dispersive shift: χ = g²/Δ * (α/(Δ+α))
        let g = self.coupling.to_hz();
        let chi = g.powi(2) / delta * (anharmonicity / (delta + anharmonicity));
        
        // T1 del qubit (Purcell limit + intrínseco)
        // T1_purcell ≈ Δ²/(g² κ)
        let kappa = substrate.mode_loss.to_hz();
        let t1_purcell = delta.powi(2) / (g.powi(2) * kappa);
        
        // T1 efectivo (asumiendo T1_intrínseco >> T1_purcell)
        let t1 = t1_purcell;
        
        // T2 ≈ 2*T1 en el límite de dephasing dominado por T1
        let t2 = t1; // Simplificación
        
        DeviceProperties {
            frequency: Some(Frequency::hz(freq)),
            anharmonicity: Some(Frequency::hz(anharmonicity)),
            t1: Some(Duration::from_secs_f64(t1)),
            t2: Some(Duration::from_secs_f64(t2)),
            dispersive_shift: Some(Frequency::hz(chi)),
        }
    }
}
```

---

## 7. Integración TAYNI

### 7.1 Ejecutor de Programas

```rust
// qspace-tayni/src/executor.rs

pub struct TayniExecutor {
    space: QSpace,
    backend: Box<dyn SimulationBackend>,
    device_map: HashMap<String, usize>, // logical qubit -> device index
}

impl TayniExecutor {
    pub fn run_program(&mut self, program: &TayniProgram, shots: usize) -> Result<ExecutionResult> {
        let mut results = Vec::with_capacity(shots);
        
        for _ in 0..shots {
            // Reset al estado inicial
            self.backend.initialize(&self.space.initial_state)?;
            
            // Ejecutar cada instrucción
            for instruction in &program.instructions {
                self.execute_instruction(instruction)?;
            }
            
            // Medir
            let measurement = self.measure_all()?;
            results.push(measurement);
        }
        
        Ok(ExecutionResult { shots: results })
    }
    
    fn execute_instruction(&mut self, instr: &Instruction) -> Result<()> {
        match instr {
            Instruction::Gate { gate, qubits } => {
                // Convertir gate a pulso/evolución
                let pulse = self.gate_to_pulse(gate, qubits)?;
                self.apply_pulse(&pulse)?;
            }
            Instruction::Measure { qubit, classical } => {
                // Medir con colapso
                let result = self.measure_qubit(*qubit)?;
                self.classical_register[*classical] = result;
            }
            // ...
        }
        Ok(())
    }
}
```

---

## 8. API y CLI

### 8.1 CLI

```rust
// qspace-cli/src/main.rs

use clap::Parser;

#[derive(Parser)]
#[command(name = "qspace")]
enum Cli {
    /// Compilar y analizar un archivo QWDL
    Compile {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Ejecutar una simulación
    Run {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value = "auto")]
        backend: String,
    },
    /// Servidor de visualización
    Viz {
        #[arg(short, long)]
        input: PathBuf,
        #[arg(long, default_value = "8080")]
        port: u16,
    },
}
```

### 8.2 Uso

```bash
# Analizar un espacio
$ qspace compile jaynes_cummings.qwdl
✓ Parsed successfully
✓ Hilbert space: 150 dimensions (15 × 2 × 5)
✓ Estimated memory: 2.4 KB
✓ Recommended backend: Fock (exact)
✓ No warnings

# Ejecutar simulación
$ qspace run jaynes_cummings.qwdl --backend fock
Running simulation...
[████████████████████████████████] 100%

Results:
  cavity.photon_number: 0.45 ± 0.02
  atom.population[excited]: 0.32 ± 0.01
  entanglement: 0.78 ebits

# Visualizar
$ qspace viz jaynes_cummings.qwdl --port 8080
Server running at http://localhost:8080
```

---

## 9. Roadmap de Implementación

### Fase 1: Core (2-3 meses)
- [ ] Parser QWDL (pest)
- [ ] IR y análisis
- [ ] Backend Fock básico
- [ ] Lindblad solver
- [ ] CLI básico

### Fase 2: Backends (2-3 meses)
- [ ] Backend Gaussiano
- [ ] Backend MPS
- [ ] Selección automática

### Fase 3: Devices (2 meses)
- [ ] Transmon
- [ ] Propiedades emergentes
- [ ] Integración TAYNI

### Fase 4: Visualización (2-3 meses)
- [ ] WebGPU renderer
- [ ] Wigner functions
- [ ] Entanglement visualization

---

*Arquitectura QSpace v0.1 - TAYNI/Nelaia*
