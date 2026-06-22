# QWDL: Quantum World Description Language

> **Especificación del Lenguaje v0.1**  
> Fecha: Junio 2026  
> Estado: Draft  
> Autor: TAYNI/Nelaia Team

---

## 1. Visión General

QWDL (Quantum World Description Language) es un lenguaje declarativo para describir "mundos cuánticos" — espacios físicos simulados donde coexisten campos, modos vibracionales, acoplamientos, y hardware cuántico virtual.

### 1.1 Filosofía de Diseño

1. **Declarativo, no imperativo**: Describes QUÉ existe, no CÓMO simularlo
2. **Físicamente fundamentado**: Los conceptos mapean a física real
3. **Composable**: Mundos pequeños se combinan en mundos grandes
4. **Honesto sobre límites**: El compilador advierte si excedes capacidad clásica

### 1.2 Ejemplo Mínimo

```qwdl
// Un átomo en una cavidad óptica (Jaynes-Cummings)
space jaynes_cummings {
    mode cavity: bosonic(cutoff: 10) {
        frequency: 5.0 GHz
    }
    
    mode atom: spin(1/2) {
        frequency: 4.8 GHz
    }
    
    coupling dipole(cavity, atom) {
        strength: 100 MHz
    }
    
    evolve lindblad(duration: 100 ns)
}
```

---

## 2. Estructura del Lenguaje

### 2.1 Unidad Principal: `space`

Todo programa QWDL define uno o más `space` (espacios cuánticos).

```qwdl
space <nombre> {
    // Contenido del espacio
}
```

Un `space` puede contener:
- `mode`: Modos cuánticos (bosónicos, fermiónicos, spin)
- `coupling`: Acoplamientos entre modos
- `environment`: Interacción con el ambiente (decoherencia)
- `device`: Hardware virtual que se "conecta" al espacio
- `initial`: Estado inicial
- `evolve`: Tipo de evolución temporal
- `observe`: Observables a medir

### 2.2 Modos Cuánticos: `mode`

Los modos son los "ingredientes" fundamentales del espacio.

#### 2.2.1 Modo Bosónico

```qwdl
mode <nombre>: bosonic(cutoff: <n>) {
    frequency: <valor> <unidad>
    levels: <n>                      // opcional, default = cutoff
}
```

Representa: fotones, fonones, excitones, plasmons, etc.

```qwdl
// Ejemplos
mode cavity: bosonic(cutoff: 15) {
    frequency: 5.0 GHz
}

mode phonon: bosonic(cutoff: 5) {
    frequency: 1.2 THz
}
```

#### 2.2.2 Modo Spin

```qwdl
mode <nombre>: spin(<S>) {
    frequency: <valor> <unidad>      // splitting de Zeeman
}
```

Representa: spins electrónicos, nucleares, qubits efectivos.

```qwdl
// Ejemplos
mode electron: spin(1/2) {
    frequency: 10 GHz
}

mode nitrogen_vacancy: spin(1) {
    frequency: 2.87 GHz
}
```

#### 2.2.3 Modo Fermiónico

```qwdl
mode <nombre>: fermionic(sites: <n>) {
    // Cadena o lattice de sitios fermiónicos
}
```

#### 2.2.4 Arrays de Modos

```qwdl
// Crear múltiples modos similares
mode site[7]: bosonic(cutoff: 2) {
    frequency: [12410, 12530, 12210, 12320, 12480, 12630, 12440] cm⁻¹
}
```

### 2.3 Acoplamientos: `coupling`

Los acoplamientos definen cómo interactúan los modos.

#### 2.3.1 Sintaxis General

```qwdl
coupling <tipo>(<modo1>, <modo2>, ...) {
    strength: <valor> <unidad>
    // parámetros específicos del tipo
}
```

#### 2.3.2 Tipos de Acoplamiento

| Tipo | Descripción | Hamiltoniano |
|------|-------------|--------------|
| `dipole` | Interacción dipolar (Jaynes-Cummings) | g(a†σ⁻ + aσ⁺) |
| `dispersive` | Acoplamiento dispersivo | χ a†a σz |
| `hopping` | Túnel entre sitios | J(a†b + ab†) |
| `kerr` | Auto-interacción | K a†a†aa |
| `cross_kerr` | Interacción cruzada | χ a†a b†b |
| `heisenberg` | Intercambio de spin | J(σx⊗σx + σy⊗σy + σz⊗σz) |
| `ising` | Interacción Ising | J σz⊗σz |
| `forster` | Transferencia de energía (FRET) | V(a†b + ab†) |

```qwdl
// Ejemplos
coupling dipole(cavity, atom) {
    strength: 100 MHz
    type: jaynes_cummings  // rotating wave approximation
}

coupling heisenberg(spin[i], spin[i+1]) for i in 0..15 {
    Jx: 1.0
    Jy: 1.0
    Jz: 1.0
}

coupling forster(site[0], site[1]) {
    strength: -87.7 cm⁻¹
}
```

### 2.4 Ambiente: `environment`

Define la interacción con el "mundo exterior" (decoherencia).

#### 2.4.1 Sintaxis

```qwdl
environment {
    <modo> -> <tipo_baño>(<parámetros>)
}
```

#### 2.4.2 Tipos de Baño

| Tipo | Descripción | Parámetros |
|------|-------------|------------|
| `thermal` | Baño térmico | n_th, kappa |
| `decay` | Decaimiento espontáneo | gamma |
| `dephasing` | Desfase puro | gamma_phi |
| `phonon_bath` | Baño de fonones estructurado | spectral_density, lambda, gamma, T |

```qwdl
environment {
    // Cavidad con pérdidas y fotones térmicos
    cavity -> thermal(n_th: 0.01, kappa: 1 MHz)
    
    // Átomo con decaimiento
    atom -> decay(gamma: 0.1 MHz)
    
    // Baño de fonones para fotosíntesis
    site[i] -> phonon_bath {
        spectral_density: drude_lorentz
        lambda: 35 cm⁻¹
        gamma: 106 cm⁻¹
        temperature: 300 K
    } for i in 0..6
}
```

### 2.5 Estado Inicial: `initial`

Define el estado cuántico al inicio de la simulación.

```qwdl
initial {
    <modo>: <estado>
}
```

#### Estados Disponibles

| Estado | Descripción | Ejemplo |
|--------|-------------|---------|
| `vacuum` | Estado vacío | `cavity: vacuum` |
| `fock(n)` | Estado de Fock | `cavity: fock(1)` |
| `coherent(α)` | Estado coherente | `cavity: coherent(2.0)` |
| `thermal(n)` | Estado térmico | `cavity: thermal(0.5)` |
| `ground` | Estado base | `atom: ground` |
| `excited` | Estado excitado | `atom: excited` |
| `superposition(...)` | Superposición | `atom: superposition(ground, excited)` |
| `squeezed(r, φ)` | Estado squeezed | `cavity: squeezed(0.5, 0)` |

```qwdl
initial {
    cavity: fock(1)      // un fotón
    atom: excited        // átomo excitado
}

// O más complejo
initial {
    cavity: coherent(2.0 + 1.0i)
    atom: superposition(0.6 * ground + 0.8 * excited)
}
```

### 2.6 Evolución: `evolve`

Define cómo evoluciona el sistema en el tiempo.

```qwdl
evolve {
    method: <método>
    duration: <tiempo>
    steps: <n>              // opcional
    // parámetros adicionales
}
```

#### Métodos de Evolución

| Método | Descripción | Cuándo usar |
|--------|-------------|-------------|
| `schrodinger` | Ecuación de Schrödinger | Sistemas cerrados |
| `lindblad` | Master equation de Lindblad | Sistemas abiertos (Markoviano) |
| `heom` | Hierarchical Equations of Motion | Sistemas abiertos (no-Markoviano) |
| `monte_carlo` | Quantum trajectories | Sistemas grandes con saltos |
| `variational` | Método variacional | Encontrar estado base |

```qwdl
evolve {
    method: lindblad
    duration: 100 ns
    steps: 1000
}

// Para encontrar estado base
evolve {
    method: variational
    find: ground_state
    tolerance: 1e-6
}
```

### 2.7 Observables: `observe`

Define qué medir durante/después de la evolución.

```qwdl
observe {
    <observable>
}
```

#### Observables Disponibles

| Observable | Descripción |
|------------|-------------|
| `<modo>.population` | Población de cada nivel |
| `<modo>.photon_number` | Número medio de fotones |
| `<modo>.quadrature(θ)` | Cuadratura a ángulo θ |
| `coherence(<m1>, <m2>)` | Coherencia entre modos |
| `entanglement(<m1>, <m2>)` | Medida de entrelazamiento |
| `wigner(<modo>)` | Función de Wigner |
| `purity` | Pureza del estado |
| `energy` | Energía total |

```qwdl
observe {
    cavity.photon_number
    atom.population
    entanglement(cavity, atom)
    wigner(cavity)
}
```

---

## 3. Hardware Virtual: `device`

Los dispositivos son "hardware cuántico" que se conecta al espacio.

### 3.1 Sintaxis

```qwdl
device <nombre>: <tipo> at <ubicación> {
    // parámetros del dispositivo
}
```

### 3.2 Tipos de Dispositivo

#### 3.2.1 Transmon Qubit

```qwdl
device qubit_0: transmon at cavity.mode[0] {
    Ec: 250 MHz          // Energía de carga
    Ej: 15 GHz           // Energía Josephson
    coupling: 100 MHz    // Acoplamiento al modo
    
    // Estos se CALCULAN del sustrato:
    // T1, T2, frecuencia, anharmonicidad
}
```

#### 3.2.2 Ion Atrapado

```qwdl
device ion_0: trapped_ion at motional.mode[0] {
    species: Ca40
    secular_frequency: 1 MHz
    coupling: 50 kHz
}
```

#### 3.2.3 Qubit Fotónico

```qwdl
device photon_qubit: dual_rail at (waveguide[0], waveguide[1]) {
    loss_per_meter: 0.2 dB
}
```

### 3.3 Propiedades Emergentes

El punto clave: las propiedades del dispositivo **emergen** del sustrato.

```qwdl
space cryostat {
    mode em: bosonic(cutoff: 10) {
        frequency: 5 GHz
    }
    
    environment {
        em -> thermal(n_th: 0.01, kappa: 1 MHz)
    }
    
    device qubit: transmon at em {
        Ec: 250 MHz
        Ej: 15 GHz
        coupling: 100 MHz
    }
    
    // El compilador CALCULA:
    // qubit.frequency ≈ sqrt(8 * Ej * Ec) - Ec ≈ 5.2 GHz
    // qubit.anharmonicity ≈ -Ec ≈ -250 MHz
    // qubit.T1 ≈ f(kappa, coupling, n_th) ≈ 50 μs
    // qubit.T2 ≈ f(T1, dephasing) ≈ 30 μs
}
```

---

## 4. Integración con TAYNI

### 4.1 Ejecutar Programas TAYNI

```qwdl
space my_lab {
    // ... definición del espacio ...
    
    device q0: transmon at cavity[0] { ... }
    device q1: transmon at cavity[1] { ... }
    
    // Ejecutar programa TAYNI
    run "bell_state.qb" on (q0, q1) {
        shots: 1000
        noise: from_space  // usa el ruido del sustrato
    }
}
```

### 4.2 Mapeo de Qubits

```qwdl
run "grover.qb" on (q0, q1, q2) {
    mapping: {
        logical[0] -> q0,
        logical[1] -> q1,
        logical[2] -> q2
    }
}
```

---

## 5. Unidades

QWDL soporta unidades físicas estándar.

### 5.1 Frecuencia/Energía
- `Hz`, `kHz`, `MHz`, `GHz`, `THz`
- `cm⁻¹` (número de onda)
- `meV`, `eV`
- `K` (temperatura como energía, kB*T)

### 5.2 Tiempo
- `ns`, `μs`, `ms`, `s`

### 5.3 Temperatura
- `K`, `mK`, `μK`

### 5.4 Conversiones Automáticas

```qwdl
// Todas estas son equivalentes para ~5 GHz:
frequency: 5.0 GHz
frequency: 0.167 cm⁻¹
frequency: 20.7 μeV
frequency: 0.24 K
```

---

## 6. Ejemplos Completos

### 6.1 Jaynes-Cummings con Decoherencia

```qwdl
space jaynes_cummings {
    mode cavity: bosonic(cutoff: 15) {
        frequency: 5.0 GHz
    }
    
    mode atom: spin(1/2) {
        frequency: 4.8 GHz
    }
    
    coupling dipole(cavity, atom) {
        strength: 100 MHz
        type: jaynes_cummings
    }
    
    environment {
        cavity -> thermal(n_th: 0.01, kappa: 1 MHz)
        atom -> decay(gamma: 0.1 MHz)
    }
    
    initial {
        cavity: fock(1)
        atom: excited
    }
    
    evolve {
        method: lindblad
        duration: 100 ns
        steps: 1000
    }
    
    observe {
        cavity.photon_number
        atom.population
        entanglement(cavity, atom)
        wigner(cavity)
    }
}
```

### 6.2 Fotosíntesis Cuántica (FMO Complex)

```qwdl
space fmo_complex {
    // 7 sitios cromóforos
    mode site[7]: bosonic(cutoff: 2) {
        frequency: [12410, 12530, 12210, 12320, 12480, 12630, 12440] cm⁻¹
    }
    
    // Acoplamientos de Förster (matriz parcial)
    coupling forster(site[0], site[1]) { strength: -87.7 cm⁻¹ }
    coupling forster(site[0], site[2]) { strength: 5.5 cm⁻¹ }
    coupling forster(site[1], site[2]) { strength: 30.8 cm⁻¹ }
    coupling forster(site[1], site[3]) { strength: -58.8 cm⁻¹ }
    // ... más acoplamientos ...
    
    // Baño de fonones (ambiente proteico)
    environment {
        site[i] -> phonon_bath {
            spectral_density: drude_lorentz
            lambda: 35 cm⁻¹
            gamma: 106 cm⁻¹
            temperature: 300 K
        } for i in 0..6
    }
    
    initial {
        site[0]: excited
        site[1..6]: ground
    }
    
    evolve {
        method: heom(depth: 5)
        duration: 1 ps
        steps: 500
    }
    
    observe {
        site[i].population for i in 0..6
        coherence(site[0], site[1])
        transfer_efficiency(from: site[0], to: site[6])
    }
}
```

### 6.3 Diseño de Transmon con Hardware Virtual

```qwdl
space transmon_design {
    // Sustrato: cavidad superconductora
    mode resonator: bosonic(cutoff: 10) {
        frequency: 7.0 GHz
    }
    
    // Ambiente criogénico
    environment {
        resonator -> thermal(n_th: 0.005, kappa: 0.5 MHz)
    }
    
    // Hardware virtual: transmon
    device qubit: transmon at resonator {
        Ec: 250 MHz
        Ej: 15 GHz
        coupling: 80 MHz
    }
    
    // Verificar propiedades emergentes
    analyze {
        print qubit.frequency        // calculado
        print qubit.anharmonicity    // calculado
        print qubit.T1               // calculado del sustrato
        print qubit.T2               // calculado
        print qubit.dispersive_shift // χ = g²/Δ
    }
    
    // Probar un gate
    initial {
        qubit: ground
    }
    
    pulse x_gate on qubit {
        type: gaussian_drag
        duration: 20 ns
        amplitude: auto  // calculado para π rotation
    }
    
    observe {
        qubit.population
        gate_fidelity(target: X)
    }
}
```

### 6.4 Cadena de Spins con Geometría Emergente

```qwdl
space spin_chain {
    mode spin[16]: spin(1/2)
    
    coupling heisenberg(spin[i], spin[i+1]) for i in 0..14 {
        Jx: 1.0
        Jy: 1.0
        Jz: 1.0
    }
    
    evolve {
        method: variational
        find: ground_state
        ansatz: mps(bond_dim: 32)
    }
    
    // Geometría emergente del entrelazamiento
    geometry {
        metric: mutual_information
        // Construye "distancias" desde correlaciones cuánticas
        // d(i,j) = f(I(i:j))
    }
    
    observe {
        entanglement_entropy(bipartition: 8)
        correlation_length
        geometry.effective_dimension
    }
}
```

---

## 7. Gramática Formal (PEG)

```peg
// Gramática simplificada de QWDL

program     = space+
space       = "space" identifier "{" space_body "}"
space_body  = (mode | coupling | environment | device | initial | evolve | observe | run)*

mode        = "mode" identifier (":" mode_type)? "{" mode_body "}"
mode_type   = "bosonic" "(" "cutoff" ":" integer ")"
            | "spin" "(" fraction ")"
            | "fermionic" "(" "sites" ":" integer ")"

coupling    = "coupling" identifier "(" identifier_list ")" ("{" coupling_body "}")? for_clause?
environment = "environment" "{" env_rule+ "}"
device      = "device" identifier ":" device_type "at" location "{" device_body "}"
initial     = "initial" "{" state_assignment+ "}"
evolve      = "evolve" "{" evolve_body "}"
observe     = "observe" "{" observable+ "}"
run         = "run" string "on" identifier_list "{" run_body "}"

// Primitivos
identifier  = [a-zA-Z_][a-zA-Z0-9_]*
integer     = [0-9]+
float       = [0-9]+ ("." [0-9]+)?
fraction    = integer "/" integer
string      = "\"" [^"]* "\""
unit        = "Hz" | "kHz" | "MHz" | "GHz" | "THz" | "ns" | "μs" | "ms" | "s" | "K" | "mK" | ...
value       = float unit?
```

---

## 8. Compilación y Ejecución

### 8.1 Pipeline

```
┌──────────┐    ┌──────────┐    ┌──────────┐    ┌──────────┐
│  QWDL    │───▶│  Parser  │───▶│   IR     │───▶│ Backend  │
│  Source  │    │  (pest)  │    │ (QSpace) │    │ Selector │
└──────────┘    └──────────┘    └──────────┘    └──────────┘
                                                     │
                     ┌───────────────────────────────┼───────────────────────────────┐
                     ▼                               ▼                               ▼
              ┌──────────┐                    ┌──────────┐                    ┌──────────┐
              │ Gaussian │                    │   Fock   │                    │   MPS    │
              │ Backend  │                    │ Backend  │                    │ Backend  │
              └──────────┘                    └──────────┘                    └──────────┘
```

### 8.2 Selección Automática de Backend

El compilador analiza el espacio y selecciona el backend óptimo:

| Condición | Backend |
|-----------|---------|
| Solo estados Gaussianos, sin Kerr | Gaussian (O(N²)) |
| Pocos modos, cutoff pequeño | Fock (exacto) |
| Muchos modos 1D, bajo entrelazamiento | MPS |
| Sistema abierto Markoviano | Lindblad |
| Sistema abierto no-Markoviano | HEOM |

### 8.3 Advertencias de Límites

```
$ qspace compile my_world.qwdl

⚠️  WARNING: Space 'big_system' requires estimated 2^45 amplitudes
    This exceeds classical simulation limits.
    
    Suggestions:
    - Reduce mode cutoffs
    - Use MPS backend with limited bond dimension
    - Consider running on quantum hardware
    
    Proceeding with truncated simulation...
```

---

## 9. Extensibilidad

### 9.1 Definir Nuevos Tipos de Acoplamiento

```qwdl
define coupling my_interaction(a: bosonic, b: spin) {
    hamiltonian: g * (a.create + a.annihilate) * b.sigma_z
    parameters: [g: strength]
}
```

### 9.2 Definir Nuevos Tipos de Dispositivo

```qwdl
define device fluxonium {
    parameters: [Ej, El, Ec, coupling]
    
    connects_to: bosonic
    
    properties {
        frequency: calculated_from(Ej, El, Ec)
        anharmonicity: calculated_from(Ej, El, Ec)
        T1: calculated_from(substrate, coupling)
    }
}
```

---

## 10. Roadmap del Lenguaje

### v0.1 (MVP)
- [x] Modos bosónicos básicos
- [x] Acoplamientos dipole, hopping
- [x] Environment thermal, decay
- [x] Evolución Lindblad
- [x] Observables básicos

### v0.2
- [ ] Modos spin
- [ ] Más tipos de acoplamiento
- [ ] Backend MPS
- [ ] Dispositivos transmon

### v0.3
- [ ] Geometría emergente
- [ ] HEOM para no-Markoviano
- [ ] Integración TAYNI completa

### v1.0
- [ ] DSL estable
- [ ] Todos los backends
- [ ] Visualización integrada
- [ ] Documentación completa

---

*Especificación QWDL v0.1 - TAYNI/Nelaia*
