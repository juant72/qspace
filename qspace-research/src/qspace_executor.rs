//! Simple quantum circuit executor for QARS
//! Self-contained state vector simulator for qubit circuits

use num_complex::Complex64;
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, FRAC_1_SQRT_2};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub success: bool,
    pub state_vector: Option<Vec<ComplexNum>>,
    pub probabilities: Option<Vec<f64>>,
    pub expectation_values: Option<Vec<ExpValue>>,
    pub execution_time_ms: u64,
    pub error: Option<String>,
    pub iterations: Vec<IterResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplexNum {
    pub re: f64,
    pub im: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpValue {
    pub observable: String,
    pub value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IterResult {
    pub iteration: usize,
    pub description: String,
    pub state_snapshot: Option<Vec<ComplexNum>>,
    pub metric_name: Option<String>,
    pub metric_value: Option<f64>,
}

pub struct QSpaceExecutor {
    n_qubits: usize,
    state: Vec<Complex64>,
    iterations: Vec<IterResult>,
}

impl QSpaceExecutor {
    pub fn new(n_qubits: usize) -> Self {
        let dim = 1 << n_qubits;
        let mut state = vec![Complex64::new(0.0, 0.0); dim];
        state[0] = Complex64::new(1.0, 0.0); // |00...0⟩
        
        Self { n_qubits, state, iterations: Vec::new() }
    }
    
    pub fn execute(&mut self, code: &str) -> ExecutionResult {
        let start = std::time::Instant::now();
        self.iterations.clear();
        
        // Reset state
        let dim = 1 << self.n_qubits;
        self.state = vec![Complex64::new(0.0, 0.0); dim];
        self.state[0] = Complex64::new(1.0, 0.0);
        
        for (i, line) in code.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("//") || line.starts_with("qreg") || line.starts_with("creg") {
                continue;
            }
            
            if let Err(e) = self.execute_line(line, i) {
                return ExecutionResult {
                    success: false,
                    state_vector: None,
                    probabilities: None,
                    expectation_values: None,
                    execution_time_ms: start.elapsed().as_millis() as u64,
                    error: Some(e),
                    iterations: self.iterations.clone(),
                };
            }
        }
        
        let state_vector: Vec<ComplexNum> = self.state.iter()
            .map(|c| ComplexNum { re: c.re, im: c.im })
            .collect();
        
        let probabilities: Vec<f64> = self.state.iter()
            .map(|c| c.norm_sqr())
            .collect();
        
        let expectations = self.calc_expectations();
        
        ExecutionResult {
            success: true,
            state_vector: Some(state_vector),
            probabilities: Some(probabilities),
            expectation_values: Some(expectations),
            execution_time_ms: start.elapsed().as_millis() as u64,
            error: None,
            iterations: self.iterations.clone(),
        }
    }
    
    fn execute_line(&mut self, line: &str, step: usize) -> Result<(), String> {
        let line = line.trim_end_matches(';').trim();
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() { return Ok(()); }
        
        let gate = parts[0].to_lowercase();
        
        match gate.as_str() {
            "h" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_h(q);
                self.record(step, format!("H q[{}]", q));
            }
            "x" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_x(q);
                self.record(step, format!("X q[{}]", q));
            }
            "y" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_y(q);
                self.record(step, format!("Y q[{}]", q));
            }
            "z" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_z(q);
                self.record(step, format!("Z q[{}]", q));
            }
            "s" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_s(q);
                self.record(step, format!("S q[{}]", q));
            }
            "t" => {
                let q = self.parse_qubit(parts.get(1).unwrap_or(&"q[0]"))?;
                self.apply_t(q);
                self.record(step, format!("T q[{}]", q));
            }
            "cx" | "cnot" => {
                let args = parts[1..].join(" ");
                let qs: Vec<&str> = args.split(',').collect();
                let c = self.parse_qubit(qs.get(0).unwrap_or(&"q[0]").trim())?;
                let t = self.parse_qubit(qs.get(1).unwrap_or(&"q[1]").trim())?;
                self.apply_cnot(c, t);
                self.record(step, format!("CNOT q[{}], q[{}]", c, t));
            }
            "cz" => {
                let args = parts[1..].join(" ");
                let qs: Vec<&str> = args.split(',').collect();
                let c = self.parse_qubit(qs.get(0).unwrap_or(&"q[0]").trim())?;
                let t = self.parse_qubit(qs.get(1).unwrap_or(&"q[1]").trim())?;
                self.apply_cz(c, t);
                self.record(step, format!("CZ q[{}], q[{}]", c, t));
            }
            "rx" | "ry" | "rz" => {
                let (angle, q) = self.parse_rotation(line)?;
                match gate.as_str() {
                    "rx" => self.apply_rx(q, angle),
                    "ry" => self.apply_ry(q, angle),
                    "rz" => self.apply_rz(q, angle),
                    _ => {}
                }
                self.record(step, format!("{}({:.3}) q[{}]", gate.to_uppercase(), angle, q));
            }
            "measure" | "barrier" => {} // Skip
            _ => {} // Unknown, skip
        }
        Ok(())
    }
    
    fn parse_qubit(&self, s: &str) -> Result<usize, String> {
        let s = s.trim();
        if s.starts_with("q[") && s.ends_with(']') {
            s[2..s.len()-1].parse().map_err(|_| format!("Invalid qubit: {}", s))
        } else {
            s.parse().map_err(|_| format!("Invalid qubit: {}", s))
        }
    }
    
    fn parse_rotation(&self, line: &str) -> Result<(f64, usize), String> {
        let start = line.find('(').ok_or("Missing (")?;
        let end = line.find(')').ok_or("Missing )")?;
        let angle_str = &line[start+1..end];
        let angle = self.parse_angle(angle_str)?;
        let rest = line[end+1..].trim().trim_end_matches(';');
        let q = self.parse_qubit(rest)?;
        Ok((angle, q))
    }
    
    fn parse_angle(&self, s: &str) -> Result<f64, String> {
        let s = s.trim().to_lowercase();
        if s == "pi" { return Ok(PI); }
        if s == "-pi" { return Ok(-PI); }
        if s.contains("pi") {
            if s.contains('/') {
                let parts: Vec<&str> = s.split('/').collect();
                let num = if parts[0].contains("pi") {
                    parts[0].replace("pi", "").replace("*", "").trim().parse::<f64>().unwrap_or(1.0) * PI
                } else {
                    parts[0].parse::<f64>().map_err(|_| format!("Bad angle: {}", s))?
                };
                let den = parts[1].parse::<f64>().map_err(|_| format!("Bad angle: {}", s))?;
                return Ok(num / den);
            }
        }
        s.parse().map_err(|_| format!("Bad angle: {}", s))
    }
    
    fn record(&mut self, step: usize, desc: String) {
        let snap: Vec<ComplexNum> = self.state.iter().map(|c| ComplexNum { re: c.re, im: c.im }).collect();
        let entropy = self.entropy();
        self.iterations.push(IterResult {
            iteration: step,
            description: desc,
            state_snapshot: Some(snap),
            metric_name: Some("entropy".into()),
            metric_value: Some(entropy),
        });
    }
    
    fn entropy(&self) -> f64 {
        self.state.iter().map(|c| {
            let p = c.norm_sqr();
            if p > 1e-10 { -p * p.log2() } else { 0.0 }
        }).sum()
    }
    
    fn calc_expectations(&self) -> Vec<ExpValue> {
        let mut exps = Vec::new();
        for q in 0..self.n_qubits {
            exps.push(ExpValue { observable: format!("Z{}", q), value: self.exp_z(q) });
        }
        exps.push(ExpValue { observable: "purity".into(), value: self.state.iter().map(|c| c.norm_sqr().powi(2)).sum() });
        exps
    }
    
    fn exp_z(&self, q: usize) -> f64 {
        let mut exp = 0.0;
        for (i, c) in self.state.iter().enumerate() {
            let bit = (i >> (self.n_qubits - 1 - q)) & 1;
            exp += if bit == 0 { 1.0 } else { -1.0 } * c.norm_sqr();
        }
        exp
    }
    
    // Gate implementations
    fn apply_single(&mut self, q: usize, mat: [[Complex64; 2]; 2]) {
        let n = self.state.len();
        let mask = 1 << (self.n_qubits - 1 - q);
        for i in 0..n {
            if i & mask == 0 {
                let j = i | mask;
                let a = self.state[i];
                let b = self.state[j];
                self.state[i] = mat[0][0] * a + mat[0][1] * b;
                self.state[j] = mat[1][0] * a + mat[1][1] * b;
            }
        }
    }
    
    fn apply_h(&mut self, q: usize) {
        let s = Complex64::new(FRAC_1_SQRT_2, 0.0);
        self.apply_single(q, [[s, s], [s, -s]]);
    }
    
    fn apply_x(&mut self, q: usize) {
        let o = Complex64::new(1.0, 0.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[z, o], [o, z]]);
    }
    
    fn apply_y(&mut self, q: usize) {
        let i = Complex64::new(0.0, 1.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[z, -i], [i, z]]);
    }
    
    fn apply_z(&mut self, q: usize) {
        let o = Complex64::new(1.0, 0.0);
        let m = Complex64::new(-1.0, 0.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[o, z], [z, m]]);
    }
    
    fn apply_s(&mut self, q: usize) {
        let o = Complex64::new(1.0, 0.0);
        let i = Complex64::new(0.0, 1.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[o, z], [z, i]]);
    }
    
    fn apply_t(&mut self, q: usize) {
        let o = Complex64::new(1.0, 0.0);
        let t = Complex64::from_polar(1.0, PI / 4.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[o, z], [z, t]]);
    }
    
    fn apply_rx(&mut self, q: usize, theta: f64) {
        let c = Complex64::new((theta / 2.0).cos(), 0.0);
        let s = Complex64::new(0.0, -(theta / 2.0).sin());
        self.apply_single(q, [[c, s], [s, c]]);
    }
    
    fn apply_ry(&mut self, q: usize, theta: f64) {
        let c = Complex64::new((theta / 2.0).cos(), 0.0);
        let s = Complex64::new((theta / 2.0).sin(), 0.0);
        self.apply_single(q, [[c, -s], [s, c]]);
    }
    
    fn apply_rz(&mut self, q: usize, theta: f64) {
        let em = Complex64::from_polar(1.0, -theta / 2.0);
        let ep = Complex64::from_polar(1.0, theta / 2.0);
        let z = Complex64::new(0.0, 0.0);
        self.apply_single(q, [[em, z], [z, ep]]);
    }
    
    fn apply_cnot(&mut self, c: usize, t: usize) {
        let n = self.state.len();
        let cm = 1 << (self.n_qubits - 1 - c);
        let tm = 1 << (self.n_qubits - 1 - t);
        for i in 0..n {
            if (i & cm) != 0 && (i & tm) == 0 {
                let j = i | tm;
                self.state.swap(i, j);
            }
        }
    }
    
    fn apply_cz(&mut self, c: usize, t: usize) {
        let n = self.state.len();
        let cm = 1 << (self.n_qubits - 1 - c);
        let tm = 1 << (self.n_qubits - 1 - t);
        for i in 0..n {
            if (i & cm) != 0 && (i & tm) != 0 {
                self.state[i] = -self.state[i];
            }
        }
    }
}
