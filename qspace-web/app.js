// QSpace Web Interface - JavaScript Application
// Simulates quantum circuits using QSpace concepts

// ============================================================================
// State Management
// ============================================================================

const state = {
    qubits: 3,
    circuit: [],
    selectedQPU: 'ibm-eagle',
    results: null,
    qpuConfigs: {
        'ibm-eagle': {
            name: 'IBM Eagle (Virtual)',
            qubits: 127,
            topology: 'Heavy-Hex',
            t1: 100,
            t2: 80,
            gateError: 0.001,
            readoutError: 0.01
        },
        'google-sycamore': {
            name: 'Google Sycamore (Virtual)',
            qubits: 53,
            topology: 'Grid',
            t1: 15,
            t2: 20,
            gateError: 0.005,
            readoutError: 0.03
        },
        'ionq-forte': {
            name: 'IonQ Forte (Virtual)',
            qubits: 32,
            topology: 'Full',
            t1: 1000,
            t2: 500,
            gateError: 0.0001,
            readoutError: 0.005
        },
        'ideal': {
            name: 'Ideal (Noiseless)',
            qubits: 'Custom',
            topology: 'Full',
            t1: '∞',
            t2: '∞',
            gateError: 0,
            readoutError: 0
        }
    }
};

// ============================================================================
// Quantum Simulation (Simplified)
// ============================================================================

class QuantumSimulator {
    constructor(nQubits) {
        this.nQubits = nQubits;
        this.dim = Math.pow(2, nQubits);
        this.stateVector = new Array(this.dim).fill(null).map(() => ({ re: 0, im: 0 }));
        this.stateVector[0] = { re: 1, im: 0 };
    }

    // Complex number operations
    cmul(a, b) {
        return {
            re: a.re * b.re - a.im * b.im,
            im: a.re * b.im + a.im * b.re
        };
    }

    cadd(a, b) {
        return { re: a.re + b.re, im: a.im + b.im };
    }

    cnorm(a) {
        return Math.sqrt(a.re * a.re + a.im * a.im);
    }

    // Gate matrices
    getGateMatrix(gate, angle = 0) {
        const sqrt2 = 1 / Math.sqrt(2);
        const c = Math.cos(angle / 2);
        const s = Math.sin(angle / 2);
        
        const gates = {
            'H': [
                [{ re: sqrt2, im: 0 }, { re: sqrt2, im: 0 }],
                [{ re: sqrt2, im: 0 }, { re: -sqrt2, im: 0 }]
            ],
            'X': [
                [{ re: 0, im: 0 }, { re: 1, im: 0 }],
                [{ re: 1, im: 0 }, { re: 0, im: 0 }]
            ],
            'Y': [
                [{ re: 0, im: 0 }, { re: 0, im: -1 }],
                [{ re: 0, im: 1 }, { re: 0, im: 0 }]
            ],
            'Z': [
                [{ re: 1, im: 0 }, { re: 0, im: 0 }],
                [{ re: 0, im: 0 }, { re: -1, im: 0 }]
            ],
            'S': [
                [{ re: 1, im: 0 }, { re: 0, im: 0 }],
                [{ re: 0, im: 0 }, { re: 0, im: 1 }]
            ],
            'T': [
                [{ re: 1, im: 0 }, { re: 0, im: 0 }],
                [{ re: 0, im: 0 }, { re: Math.cos(Math.PI/4), im: Math.sin(Math.PI/4) }]
            ],
            'Rx': [
                [{ re: c, im: 0 }, { re: 0, im: -s }],
                [{ re: 0, im: -s }, { re: c, im: 0 }]
            ],
            'Ry': [
                [{ re: c, im: 0 }, { re: -s, im: 0 }],
                [{ re: s, im: 0 }, { re: c, im: 0 }]
            ],
            'Rz': [
                [{ re: Math.cos(-angle/2), im: Math.sin(-angle/2) }, { re: 0, im: 0 }],
                [{ re: 0, im: 0 }, { re: Math.cos(angle/2), im: Math.sin(angle/2) }]
            ]
        };
        return gates[gate] || gates['H'];
    }

    // Apply single-qubit gate
    applySingleQubitGate(gate, qubit, angle = 0) {
        const matrix = this.getGateMatrix(gate, angle);
        const newState = new Array(this.dim).fill(null).map(() => ({ re: 0, im: 0 }));

        for (let i = 0; i < this.dim; i++) {
            const bit = (i >> qubit) & 1;
            const i0 = i & ~(1 << qubit);
            const i1 = i | (1 << qubit);

            if (bit === 0) {
                newState[i0] = this.cadd(
                    this.cmul(matrix[0][0], this.stateVector[i0]),
                    this.cmul(matrix[0][1], this.stateVector[i1])
                );
                newState[i1] = this.cadd(
                    this.cmul(matrix[1][0], this.stateVector[i0]),
                    this.cmul(matrix[1][1], this.stateVector[i1])
                );
            }
        }

        this.stateVector = newState;
    }

    // Apply CNOT gate
    applyCNOT(control, target) {
        const newState = [...this.stateVector.map(c => ({ ...c }))];

        for (let i = 0; i < this.dim; i++) {
            const controlBit = (i >> control) & 1;
            if (controlBit === 1) {
                const j = i ^ (1 << target);
                const temp = newState[i];
                newState[i] = newState[j];
                newState[j] = temp;
            }
        }

        this.stateVector = newState;
    }

    // Apply CZ gate
    applyCZ(q1, q2) {
        for (let i = 0; i < this.dim; i++) {
            const b1 = (i >> q1) & 1;
            const b2 = (i >> q2) & 1;
            if (b1 === 1 && b2 === 1) {
                this.stateVector[i].re *= -1;
                this.stateVector[i].im *= -1;
            }
        }
    }

    // Get probabilities
    getProbabilities() {
        return this.stateVector.map(c => c.re * c.re + c.im * c.im);
    }

    // Measure (sample)
    measure() {
        const probs = this.getProbabilities();
        const r = Math.random();
        let cumulative = 0;
        for (let i = 0; i < this.dim; i++) {
            cumulative += probs[i];
            if (r < cumulative) {
                return i;
            }
        }
        return this.dim - 1;
    }

    // Run circuit
    runCircuit(circuit) {
        for (const op of circuit) {
            switch (op.gate) {
                case 'H':
                case 'X':
                case 'Y':
                case 'Z':
                case 'S':
                case 'T':
                    this.applySingleQubitGate(op.gate, op.qubit);
                    break;
                case 'Rx':
                case 'Ry':
                case 'Rz':
                    this.applySingleQubitGate(op.gate, op.qubit, op.angle || 0);
                    break;
                case 'CNOT':
                    this.applyCNOT(op.control, op.target);
                    break;
                case 'CZ':
                    this.applyCZ(op.control, op.target);
                    break;
                case 'SWAP':
                    this.applyCNOT(op.control, op.target);
                    this.applyCNOT(op.target, op.control);
                    this.applyCNOT(op.control, op.target);
                    break;
            }
        }
    }
}

// ============================================================================
// UI Functions
// ============================================================================

function renderCircuit() {
    const grid = document.getElementById('circuitGrid');
    let html = '';

    for (let q = 0; q < state.qubits; q++) {
        html += `<div class="qubit-row">
            <div class="qubit-label">q${q}</div>
            <div class="qubit-wire" id="wire-${q}" ondrop="dropGate(event, ${q})" ondragover="allowDrop(event)">`;

        // Add gates for this qubit
        const gatesOnQubit = state.circuit.filter(g => 
            g.qubit === q || g.control === q || g.target === q
        );

        for (const gate of state.circuit) {
            if (gate.qubit === q) {
                html += `<div class="gate-block" title="${gate.gate}">${gate.gate[0]}</div>`;
            } else if (gate.control === q) {
                html += `<div class="gate-block cnot-control" title="Control"></div>`;
            } else if (gate.target === q) {
                html += `<div class="gate-block cnot-target" title="Target"></div>`;
            }
        }

        html += `</div></div>`;
    }

    grid.innerHTML = html;
}

function renderTopology() {
    const grid = document.getElementById('topologyGrid');
    let html = '';
    
    for (let i = 0; i < Math.min(state.qubits, 25); i++) {
        const active = i < state.qubits ? '' : 'inactive';
        html += `<div class="topology-qubit ${active}">${i}</div>`;
    }
    
    grid.innerHTML = html;
}

function updateStateDisplay(probs) {
    const container = document.getElementById('stateVector');
    let html = '';

    // Sort by probability and show top states
    const indexed = probs.map((p, i) => ({ prob: p, index: i }))
        .filter(x => x.prob > 0.001)
        .sort((a, b) => b.prob - a.prob)
        .slice(0, 8);

    for (const { prob, index } of indexed) {
        const basis = index.toString(2).padStart(state.qubits, '0');
        const percent = (prob * 100).toFixed(1);
        html += `
            <div class="state-item">
                <span class="state-basis">|${basis}⟩</span>
                <div style="display:flex; align-items:center">
                    <span class="state-prob">${percent}%</span>
                    <div class="prob-bar"><div class="prob-fill" style="width:${prob * 100}%"></div></div>
                </div>
            </div>`;
    }

    container.innerHTML = html;
}

function updateMeasurementResults(counts, shots) {
    const container = document.getElementById('measurementResults');
    let html = '';

    const sorted = Object.entries(counts).sort((a, b) => b[1] - a[1]);

    for (const [bitstring, count] of sorted.slice(0, 6)) {
        const percent = (count / shots * 100).toFixed(1);
        html += `
            <div class="measurement-bar">
                <div class="measurement-label">
                    <span>|${bitstring}⟩</span>
                    <span>${count} shots</span>
                </div>
                <div class="measurement-track">
                    <div class="measurement-fill" style="width:${percent}%">${percent}%</div>
                </div>
            </div>`;
    }

    container.innerHTML = html;
}

function updateQPUInfo() {
    const config = state.qpuConfigs[state.selectedQPU];
    const container = document.getElementById('qpuInfo');
    
    container.innerHTML = `
        <h4>${config.name}</h4>
        <div class="qpu-stat">
            <span class="qpu-stat-label">Qubits</span>
            <span>${config.qubits}</span>
        </div>
        <div class="qpu-stat">
            <span class="qpu-stat-label">Topology</span>
            <span>${config.topology}</span>
        </div>
        <div class="qpu-stat">
            <span class="qpu-stat-label">T1</span>
            <span>${config.t1} μs</span>
        </div>
        <div class="qpu-stat">
            <span class="qpu-stat-label">T2</span>
            <span>${config.t2} μs</span>
        </div>
        <div class="qpu-stat">
            <span class="qpu-stat-label">Gate Error</span>
            <span>${(config.gateError * 100).toFixed(2)}%</span>
        </div>
        <div class="qpu-stat">
            <span class="qpu-stat-label">Readout Error</span>
            <span>${(config.readoutError * 100).toFixed(1)}%</span>
        </div>`;
}

function log(message, type = '') {
    const console = document.getElementById('consoleOutput');
    const timestamp = new Date().toLocaleTimeString();
    console.innerHTML += `<div class="${type}">[${timestamp}] ${message}</div>`;
    console.scrollTop = console.scrollHeight;
}

// ============================================================================
// Actions
// ============================================================================

function selectQPU(qpuId) {
    state.selectedQPU = qpuId;
    
    // Update UI
    document.querySelectorAll('.qpu-card').forEach(card => card.classList.remove('active'));
    event.currentTarget.classList.add('active');
    
    updateQPUInfo();
    log(`Selected QPU: ${state.qpuConfigs[qpuId].name}`, 'info');
}

function addGate(gate) {
    // Prompt for qubit selection
    let qubit = 0;
    
    if (['CNOT', 'CZ', 'SWAP', 'iSWAP'].includes(gate)) {
        if (state.qubits < 2) {
            log('Need at least 2 qubits for two-qubit gates', 'error');
            return;
        }
        const control = parseInt(prompt(`${gate}: Enter control qubit (0-${state.qubits-1}):`, '0'));
        const target = parseInt(prompt(`${gate}: Enter target qubit (0-${state.qubits-1}):`, '1'));
        
        if (isNaN(control) || isNaN(target) || control < 0 || target < 0 || 
            control >= state.qubits || target >= state.qubits || control === target) {
            log('Invalid qubit selection', 'error');
            return;
        }
        
        state.circuit.push({ gate, control, target });
        log(`Added ${gate}(${control}, ${target})`, 'success');
    } else if (['Rx', 'Ry', 'Rz'].includes(gate)) {
        qubit = parseInt(prompt(`${gate}: Enter qubit (0-${state.qubits-1}):`, '0'));
        const angle = parseFloat(prompt(`${gate}: Enter angle in radians (e.g., 1.57 for π/2):`, '1.57'));
        
        if (isNaN(qubit) || qubit < 0 || qubit >= state.qubits || isNaN(angle)) {
            log('Invalid input', 'error');
            return;
        }
        
        state.circuit.push({ gate, qubit, angle });
        log(`Added ${gate}(${qubit}, ${angle.toFixed(3)})`, 'success');
    } else if (gate === 'Measure') {
        qubit = parseInt(prompt(`Measure: Enter qubit (0-${state.qubits-1}):`, '0'));
        if (isNaN(qubit) || qubit < 0 || qubit >= state.qubits) {
            log('Invalid qubit', 'error');
            return;
        }
        state.circuit.push({ gate, qubit });
        log(`Added Measure(${qubit})`, 'success');
    } else {
        qubit = parseInt(prompt(`${gate}: Enter qubit (0-${state.qubits-1}):`, '0'));
        if (isNaN(qubit) || qubit < 0 || qubit >= state.qubits) {
            log('Invalid qubit', 'error');
            return;
        }
        state.circuit.push({ gate, qubit });
        log(`Added ${gate}(${qubit})`, 'success');
    }
    
    renderCircuit();
}

function clearCircuit() {
    state.circuit = [];
    renderCircuit();
    log('Circuit cleared', 'info');
    
    // Reset displays
    document.getElementById('stateVector').innerHTML = `
        <div class="state-item">
            <span class="state-basis">|${'0'.repeat(state.qubits)}⟩</span>
            <div style="display:flex; align-items:center">
                <span class="state-prob">100%</span>
                <div class="prob-bar"><div class="prob-fill" style="width:100%"></div></div>
            </div>
        </div>`;
    
    document.getElementById('measurementResults').innerHTML = `
        <div style="text-align:center; color:var(--text-secondary); padding:1rem">
            Run simulation to see results
        </div>`;
}

function updateQubits() {
    state.qubits = parseInt(document.getElementById('qubitCount').value);
    state.circuit = [];
    renderCircuit();
    renderTopology();
    log(`Updated to ${state.qubits} qubits`, 'info');
}

function runSimulation() {
    log('Running simulation...', 'info');
    
    const sim = new QuantumSimulator(state.qubits);
    sim.runCircuit(state.circuit);
    
    const probs = sim.getProbabilities();
    updateStateDisplay(probs);
    
    log(`Simulation complete. ${state.circuit.length} gates executed.`, 'success');
}

function runShots() {
    const shots = 1000;
    log(`Running ${shots} shots...`, 'info');
    
    const counts = {};
    const config = state.qpuConfigs[state.selectedQPU];
    
    for (let i = 0; i < shots; i++) {
        const sim = new QuantumSimulator(state.qubits);
        sim.runCircuit(state.circuit);
        
        let result = sim.measure();
        
        // Apply readout error
        if (config.readoutError > 0) {
            for (let q = 0; q < state.qubits; q++) {
                if (Math.random() < config.readoutError) {
                    result ^= (1 << q);
                }
            }
        }
        
        const bitstring = result.toString(2).padStart(state.qubits, '0');
        counts[bitstring] = (counts[bitstring] || 0) + 1;
    }
    
    updateMeasurementResults(counts, shots);
    log(`Completed ${shots} shots. ${Object.keys(counts).length} unique outcomes.`, 'success');
}

function loadBell() {
    state.qubits = 2;
    document.getElementById('qubitCount').value = '2';
    state.circuit = [
        { gate: 'H', qubit: 0 },
        { gate: 'CNOT', control: 0, target: 1 }
    ];
    renderCircuit();
    renderTopology();
    log('Loaded Bell state circuit', 'info');
}

function loadGHZ() {
    state.qubits = 3;
    document.getElementById('qubitCount').value = '3';
    state.circuit = [
        { gate: 'H', qubit: 0 },
        { gate: 'CNOT', control: 0, target: 1 },
        { gate: 'CNOT', control: 0, target: 2 }
    ];
    renderCircuit();
    renderTopology();
    log('Loaded GHZ state circuit', 'info');
}

function loadQFT() {
    state.qubits = 3;
    document.getElementById('qubitCount').value = '3';
    state.circuit = [
        { gate: 'H', qubit: 0 },
        { gate: 'S', qubit: 0 },
        { gate: 'H', qubit: 1 },
        { gate: 'CNOT', control: 1, target: 0 },
        { gate: 'H', qubit: 2 }
    ];
    renderCircuit();
    renderTopology();
    log('Loaded QFT circuit (simplified)', 'info');
}

function clearConsole() {
    document.getElementById('consoleOutput').innerHTML = '';
}

function exportCircuit() {
    const qasm = generateQASM();
    log('QASM exported to clipboard', 'success');
    navigator.clipboard.writeText(qasm);
}

function generateQASM() {
    let qasm = `OPENQASM 2.0;\ninclude "qelib1.inc";\n\n`;
    qasm += `qreg q[${state.qubits}];\ncreg c[${state.qubits}];\n\n`;
    
    for (const op of state.circuit) {
        if (op.gate === 'CNOT') {
            qasm += `cx q[${op.control}], q[${op.target}];\n`;
        } else if (op.gate === 'CZ') {
            qasm += `cz q[${op.control}], q[${op.target}];\n`;
        } else {
            qasm += `${op.gate.toLowerCase()} q[${op.qubit}];\n`;
        }
    }
    
    return qasm;
}

function showHelp() {
    alert(`QSpace Web Interface

1. Select a Virtual QPU from the left panel
2. Add gates by clicking the gate buttons
3. Click "Run" to simulate the circuit
4. Click "1000 Shots" to run multiple measurements

Quick Circuits:
- Bell State: Creates entangled pair
- GHZ State: Creates multi-qubit entanglement
- QFT: Quantum Fourier Transform

Keyboard shortcuts:
- H: Add Hadamard
- X: Add Pauli-X
- C: Add CNOT
- R: Run simulation`);
}

// Drag and drop (placeholder)
function allowDrop(ev) {
    ev.preventDefault();
}

function dropGate(ev, qubit) {
    ev.preventDefault();
}

// ============================================================================
// Initialization
// ============================================================================

document.addEventListener('DOMContentLoaded', () => {
    renderCircuit();
    renderTopology();
    updateQPUInfo();
    
    // Keyboard shortcuts
    document.addEventListener('keydown', (e) => {
        if (e.target.tagName === 'INPUT') return;
        
        switch (e.key.toLowerCase()) {
            case 'h': addGate('H'); break;
            case 'x': addGate('X'); break;
            case 'y': addGate('Y'); break;
            case 'z': addGate('Z'); break;
            case 'c': addGate('CNOT'); break;
            case 'r': if (e.ctrlKey) runSimulation(); break;
        }
    });
});
