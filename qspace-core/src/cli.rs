//! QSpace CLI - Interactive Quantum Simulation Environment
//!
//! Provides a command-line interface to QSpace as a virtual quantum world.

use crate::views::qubit::{QubitView, Gate};
use crate::error::Result;
use std::io::{self, Write};

/// QSpace Session - represents an active quantum simulation
pub struct QSpaceSession {
    qubit_view: QubitView,
    n_qubits: usize,
    history: Vec<String>,
    noise_enabled: bool,
    t1: f64,
    t2: f64,
}

impl QSpaceSession {
    /// Create a new quantum space with n qubits
    pub fn new(n_qubits: usize) -> Result<Self> {
        let qubit_view = QubitView::new(n_qubits)?;
        
        Ok(Self {
            qubit_view,
            n_qubits,
            history: Vec::new(),
            noise_enabled: false,
            t1: 50.0,
            t2: 30.0,
        })
    }

    /// Execute a command
    pub fn execute(&mut self, command: &str) -> std::result::Result<String, String> {
        let parts: Vec<&str> = command.trim().split_whitespace().collect();
        if parts.is_empty() {
            return Ok(String::new());
        }

        self.history.push(command.to_string());

        match parts[0].to_lowercase().as_str() {
            // Single-qubit gates
            "h" | "hadamard" => self.gate_single(Gate::H, &parts),
            "x" | "not" => self.gate_single(Gate::X, &parts),
            "y" => self.gate_single(Gate::Y, &parts),
            "z" => self.gate_single(Gate::Z, &parts),
            "s" => self.gate_single(Gate::S, &parts),
            "t" => self.gate_single(Gate::T, &parts),
            "rx" => self.gate_rotation(|a| Gate::Rx(a), &parts),
            "ry" => self.gate_rotation(|a| Gate::Ry(a), &parts),
            "rz" => self.gate_rotation(|a| Gate::Rz(a), &parts),

            // Two-qubit gates
            "cnot" | "cx" => self.gate_two(Gate::CNOT, &parts),
            "cz" => self.gate_two(Gate::CZ, &parts),
            "swap" => self.gate_two(Gate::SWAP, &parts),

            // State operations
            "reset" => self.reset(),
            "state" | "show" => self.show_state(),
            "probs" | "probabilities" => self.show_probabilities(),
            "measure" => self.measure(&parts),

            // Noise
            "noise" => self.toggle_noise(&parts),
            "t1" => self.set_t1(&parts),
            "t2" => self.set_t2(&parts),

            // Information
            "info" => self.show_info(),
            "history" => self.show_history(),
            "help" | "?" => self.show_help(),

            // Circuits
            "bell" => self.create_bell(),
            "ghz" => self.create_ghz(),

            _ => Err(format!("Unknown command: {}. Type 'help' for commands.", parts[0])),
        }
    }

    fn gate_single(&mut self, gate: Gate, parts: &[&str]) -> std::result::Result<String, String> {
        let qubit = self.parse_qubit(parts, 1)?;
        self.qubit_view.apply(gate, qubit).map_err(|e| e.to_string())?;
        Ok(format!("{:?} applied to qubit {}", gate, qubit))
    }

    fn gate_rotation<F>(&mut self, gate_fn: F, parts: &[&str]) -> std::result::Result<String, String>
    where
        F: Fn(f64) -> Gate,
    {
        let qubit = self.parse_qubit(parts, 1)?;
        let angle = self.parse_angle(parts, 2)?;
        let gate = gate_fn(angle);
        self.qubit_view.apply(gate, qubit).map_err(|e| e.to_string())?;
        Ok(format!("{:?} applied to qubit {}", gate, qubit))
    }

    fn gate_two(&mut self, gate: Gate, parts: &[&str]) -> std::result::Result<String, String> {
        let control = self.parse_qubit(parts, 1)?;
        let target = self.parse_qubit(parts, 2)?;
        self.qubit_view.apply2(gate, control, target).map_err(|e| e.to_string())?;
        Ok(format!("{:?} applied: control={}, target={}", gate, control, target))
    }

    fn reset(&mut self) -> std::result::Result<String, String> {
        self.qubit_view = QubitView::new(self.n_qubits).map_err(|e| e.to_string())?;
        Ok(format!("Reset to |{}⟩", "0".repeat(self.n_qubits)))
    }

    fn show_state(&self) -> std::result::Result<String, String> {
        let state = self.qubit_view.state_vector();
        let mut output = String::from("State vector:\n");
        let dim = 1 << self.n_qubits;
        
        for i in 0..dim {
            let amp = state[i];
            if amp.norm() > 1e-10 {
                let basis = format!("{:0width$b}", i, width = self.n_qubits);
                output.push_str(&format!("  |{}⟩: {:.4} + {:.4}i  (prob: {:.4})\n", 
                    basis, amp.re, amp.im, amp.norm_sqr()));
            }
        }
        Ok(output)
    }

    fn show_probabilities(&self) -> std::result::Result<String, String> {
        let probs = self.qubit_view.probabilities();
        let mut output = String::from("Probabilities:\n");
        
        for (i, p) in probs.iter().enumerate() {
            if *p > 1e-10 {
                let basis = format!("{:0width$b}", i, width = self.n_qubits);
                let bar_len = (p * 40.0) as usize;
                let bar: String = "█".repeat(bar_len);
                output.push_str(&format!("  |{}⟩: {:.4} {}\n", basis, p, bar));
            }
        }
        Ok(output)
    }

    fn measure(&mut self, _parts: &[&str]) -> std::result::Result<String, String> {
        let probs = self.qubit_view.probabilities();
        
        let r: f64 = rand_float();
        let mut cumulative = 0.0;
        let mut result = 0;
        
        for (i, p) in probs.iter().enumerate() {
            cumulative += p;
            if r < cumulative {
                result = i;
                break;
            }
        }
        
        let basis = format!("{:0width$b}", result, width = self.n_qubits);
        Ok(format!("Measurement result: |{}⟩", basis))
    }

    fn toggle_noise(&mut self, parts: &[&str]) -> std::result::Result<String, String> {
        if parts.len() > 1 {
            self.noise_enabled = parts[1] == "on" || parts[1] == "true";
        } else {
            self.noise_enabled = !self.noise_enabled;
        }
        Ok(format!("Noise: {}", if self.noise_enabled { "ON" } else { "OFF" }))
    }

    fn set_t1(&mut self, parts: &[&str]) -> std::result::Result<String, String> {
        if parts.len() > 1 {
            self.t1 = parts[1].parse().map_err(|_| "Invalid T1")?;
        }
        Ok(format!("T1 = {} μs", self.t1))
    }

    fn set_t2(&mut self, parts: &[&str]) -> std::result::Result<String, String> {
        if parts.len() > 1 {
            self.t2 = parts[1].parse().map_err(|_| "Invalid T2")?;
        }
        Ok(format!("T2 = {} μs", self.t2))
    }

    fn create_bell(&mut self) -> std::result::Result<String, String> {
        if self.n_qubits < 2 {
            return Err("Bell state requires at least 2 qubits".to_string());
        }
        self.reset()?;
        self.qubit_view.apply(Gate::H, 0).map_err(|e| e.to_string())?;
        self.qubit_view.apply2(Gate::CNOT, 0, 1).map_err(|e| e.to_string())?;
        Ok("Created Bell state: (|00⟩ + |11⟩)/√2".to_string())
    }

    fn create_ghz(&mut self) -> std::result::Result<String, String> {
        self.reset()?;
        self.qubit_view.apply(Gate::H, 0).map_err(|e| e.to_string())?;
        for i in 1..self.n_qubits {
            self.qubit_view.apply2(Gate::CNOT, 0, i).map_err(|e| e.to_string())?;
        }
        Ok(format!("Created {}-qubit GHZ state", self.n_qubits))
    }

    fn show_info(&self) -> std::result::Result<String, String> {
        Ok(format!(
            "QSpace Session Info:\n\
             ─────────────────────\n\
             Qubits: {}\n\
             Hilbert space dim: {}\n\
             Noise: {}\n\
             T1: {} μs\n\
             T2: {} μs\n\
             Commands executed: {}",
            self.n_qubits,
            1 << self.n_qubits,
            if self.noise_enabled { "ON" } else { "OFF" },
            self.t1,
            self.t2,
            self.history.len()
        ))
    }

    fn show_history(&self) -> std::result::Result<String, String> {
        let mut output = String::from("Command history:\n");
        for (i, cmd) in self.history.iter().enumerate() {
            output.push_str(&format!("  {}: {}\n", i + 1, cmd));
        }
        Ok(output)
    }

    fn show_help(&self) -> std::result::Result<String, String> {
        Ok(r#"
QSpace Interactive Commands
═══════════════════════════

GATES (single qubit):
  h <q>          Hadamard gate
  x <q>          Pauli-X (NOT)
  y <q>          Pauli-Y
  z <q>          Pauli-Z
  s <q>          S gate (π/4)
  t <q>          T gate (π/8)
  rx <q> <θ>     Rotation around X
  ry <q> <θ>     Rotation around Y
  rz <q> <θ>     Rotation around Z

GATES (two-qubit):
  cnot <c> <t>   CNOT (controlled-X)
  cz <q1> <q2>   Controlled-Z
  swap <q1> <q2> SWAP gate

STATE:
  reset          Reset to |00...0⟩
  state          Show state vector
  probs          Show probabilities
  measure        Measure all qubits

CIRCUITS:
  bell           Create Bell state
  ghz            Create GHZ state

NOISE:
  noise [on|off] Toggle noise
  t1 <value>     Set T1 (μs)
  t2 <value>     Set T2 (μs)

INFO:
  info           Session info
  history        Command history
  help           This help

Examples:
  h 0            Apply H to qubit 0
  cnot 0 1       CNOT with control=0, target=1
  rx 0 3.14159   Rotate qubit 0 by π around X
"#.to_string())
    }

    fn parse_qubit(&self, parts: &[&str], index: usize) -> std::result::Result<usize, String> {
        if parts.len() <= index {
            return Err(format!("Missing qubit argument"));
        }
        let q: usize = parts[index].parse().map_err(|_| "Invalid qubit number")?;
        if q >= self.n_qubits {
            return Err(format!("Qubit {} out of range (0-{})", q, self.n_qubits - 1));
        }
        Ok(q)
    }

    fn parse_angle(&self, parts: &[&str], index: usize) -> std::result::Result<f64, String> {
        if parts.len() <= index {
            return Err("Missing angle argument".to_string());
        }
        let s = parts[index];
        if s.contains("pi") || s.contains("π") {
            let s = s.replace("pi", "").replace("π", "");
            let factor: f64 = if s.is_empty() || s == "+" {
                1.0
            } else if s == "-" {
                -1.0
            } else {
                s.parse().unwrap_or(1.0)
            };
            Ok(factor * std::f64::consts::PI)
        } else {
            s.parse().map_err(|_| "Invalid angle".to_string())
        }
    }
}

fn rand_float() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    ((seed as f64 * 1.23456789) % 1.0).abs()
}

/// Run interactive session
pub fn run_interactive(n_qubits: usize) {
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║           QSpace - Quantum Simulation Environment         ║");
    println!("║                    Virtual QPU v1.0                       ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    println!();
    println!("Initialized {} qubit quantum space.", n_qubits);
    println!("Type 'help' for available commands, 'exit' to quit.");
    println!();

    let mut session = match QSpaceSession::new(n_qubits) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to create session: {}", e);
            return;
        }
    };

    loop {
        print!("qspace[{}q]> ", n_qubits);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        if input == "exit" || input == "quit" || input == "q" {
            println!("Goodbye!");
            break;
        }

        match session.execute(input) {
            Ok(output) => {
                if !output.is_empty() {
                    println!("{}", output);
                }
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
        println!();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_creation() {
        let session = QSpaceSession::new(3);
        assert!(session.is_ok());
    }

    #[test]
    fn test_gate_execution() {
        let mut session = QSpaceSession::new(2).unwrap();
        assert!(session.execute("h 0").is_ok());
        assert!(session.execute("cnot 0 1").is_ok());
    }

    #[test]
    fn test_bell_state() {
        let mut session = QSpaceSession::new(2).unwrap();
        assert!(session.execute("bell").is_ok());
    }
}
