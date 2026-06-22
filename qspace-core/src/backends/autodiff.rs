//! Automatic Differentiation for Quantum Tensor Networks
//!
//! Implements reverse-mode automatic differentiation (backpropagation)
//! for variational quantum algorithms and tensor network optimization.

use ndarray::{Array1, Array2, Array3};
use num_complex::Complex64;
use std::collections::HashMap;

/// A differentiable tensor with gradient tracking
#[derive(Clone, Debug)]
pub struct DiffTensor {
    /// The tensor data
    pub data: Array2<Complex64>,
    /// Gradient (same shape as data)
    pub grad: Option<Array2<Complex64>>,
    /// Whether this tensor requires gradient
    pub requires_grad: bool,
    /// Unique identifier for the computation graph
    id: usize,
}

impl DiffTensor {
    pub fn new(data: Array2<Complex64>, requires_grad: bool) -> Self {
        static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        Self {
            data,
            grad: None,
            requires_grad,
            id: COUNTER.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
        }
    }

    pub fn zeros(shape: (usize, usize), requires_grad: bool) -> Self {
        Self::new(Array2::zeros(shape), requires_grad)
    }

    pub fn eye(n: usize, requires_grad: bool) -> Self {
        let data = Array2::eye(n).mapv(|x| Complex64::new(x, 0.0));
        Self::new(data, requires_grad)
    }

    /// Zero out the gradient
    pub fn zero_grad(&mut self) {
        if self.requires_grad {
            self.grad = Some(Array2::zeros(self.data.dim()));
        }
    }

    /// Accumulate gradient
    pub fn accumulate_grad(&mut self, grad: &Array2<Complex64>) {
        if self.requires_grad {
            match &mut self.grad {
                Some(g) => *g = &*g + grad,
                None => self.grad = Some(grad.clone()),
            }
        }
    }
}

/// Operation types in the computation graph
#[derive(Clone, Debug)]
pub enum OpType {
    MatMul,
    Add,
    Scale(Complex64),
    Conjugate,
    Transpose,
    Trace,
    ElementWise(String),
}

/// A node in the computation graph
#[derive(Clone, Debug)]
pub struct ComputeNode {
    pub op: OpType,
    pub inputs: Vec<usize>,
    pub output_id: usize,
}

/// Computation graph for automatic differentiation
pub struct ComputeGraph {
    nodes: Vec<ComputeNode>,
    tensors: HashMap<usize, DiffTensor>,
    next_id: usize,
}

impl ComputeGraph {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            tensors: HashMap::new(),
            next_id: 0,
        }
    }

    /// Register a tensor in the graph
    pub fn register(&mut self, tensor: DiffTensor) -> usize {
        let id = tensor.id;
        self.tensors.insert(id, tensor);
        if id >= self.next_id {
            self.next_id = id + 1;
        }
        id
    }

    /// Create a new tensor and register it
    pub fn tensor(&mut self, data: Array2<Complex64>, requires_grad: bool) -> usize {
        let tensor = DiffTensor::new(data, requires_grad);
        self.register(tensor)
    }

    /// Matrix multiplication: C = A @ B
    pub fn matmul(&mut self, a_id: usize, b_id: usize) -> usize {
        let a = &self.tensors[&a_id];
        let b = &self.tensors[&b_id];
        
        let c_data = a.data.dot(&b.data);
        let requires_grad = a.requires_grad || b.requires_grad;
        
        let c = DiffTensor::new(c_data, requires_grad);
        let c_id = c.id;
        self.tensors.insert(c_id, c);
        
        self.nodes.push(ComputeNode {
            op: OpType::MatMul,
            inputs: vec![a_id, b_id],
            output_id: c_id,
        });
        
        c_id
    }

    /// Addition: C = A + B
    pub fn add(&mut self, a_id: usize, b_id: usize) -> usize {
        let a = &self.tensors[&a_id];
        let b = &self.tensors[&b_id];
        
        let c_data = &a.data + &b.data;
        let requires_grad = a.requires_grad || b.requires_grad;
        
        let c = DiffTensor::new(c_data, requires_grad);
        let c_id = c.id;
        self.tensors.insert(c_id, c);
        
        self.nodes.push(ComputeNode {
            op: OpType::Add,
            inputs: vec![a_id, b_id],
            output_id: c_id,
        });
        
        c_id
    }

    /// Scale: B = α * A
    pub fn scale(&mut self, a_id: usize, alpha: Complex64) -> usize {
        let a = &self.tensors[&a_id];
        
        let b_data = a.data.mapv(|x| x * alpha);
        let requires_grad = a.requires_grad;
        
        let b = DiffTensor::new(b_data, requires_grad);
        let b_id = b.id;
        self.tensors.insert(b_id, b);
        
        self.nodes.push(ComputeNode {
            op: OpType::Scale(alpha),
            inputs: vec![a_id],
            output_id: b_id,
        });
        
        b_id
    }

    /// Conjugate transpose: B = A†
    pub fn adjoint(&mut self, a_id: usize) -> usize {
        let a = &self.tensors[&a_id];
        
        let b_data = a.data.t().mapv(|x| x.conj());
        let requires_grad = a.requires_grad;
        
        let b = DiffTensor::new(b_data, requires_grad);
        let b_id = b.id;
        self.tensors.insert(b_id, b);
        
        self.nodes.push(ComputeNode {
            op: OpType::Conjugate,
            inputs: vec![a_id],
            output_id: b_id,
        });
        
        b_id
    }

    /// Trace: scalar = Tr(A)
    pub fn trace(&mut self, a_id: usize) -> Complex64 {
        let a = &self.tensors[&a_id];
        let n = a.data.nrows().min(a.data.ncols());
        
        let tr: Complex64 = (0..n).map(|i| a.data[[i, i]]).sum();
        
        self.nodes.push(ComputeNode {
            op: OpType::Trace,
            inputs: vec![a_id],
            output_id: a_id, // Trace doesn't create new tensor
        });
        
        tr
    }

    /// Backward pass: compute gradients
    pub fn backward(&mut self, output_id: usize, output_grad: Array2<Complex64>) {
        // Initialize output gradient
        if let Some(tensor) = self.tensors.get_mut(&output_id) {
            tensor.accumulate_grad(&output_grad);
        }

        // Traverse computation graph in reverse
        for node in self.nodes.iter().rev() {
            let out_grad = match self.tensors.get(&node.output_id) {
                Some(t) => t.grad.clone(),
                None => continue,
            };

            if let Some(grad) = out_grad {
                match &node.op {
                    OpType::MatMul => {
                        // C = A @ B
                        // dL/dA = dL/dC @ B^T
                        // dL/dB = A^T @ dL/dC
                        let a_id = node.inputs[0];
                        let b_id = node.inputs[1];
                        
                        let b_data = self.tensors[&b_id].data.clone();
                        let a_data = self.tensors[&a_id].data.clone();
                        
                        let grad_a = grad.dot(&b_data.t());
                        let grad_b = a_data.t().dot(&grad);
                        
                        if let Some(a) = self.tensors.get_mut(&a_id) {
                            a.accumulate_grad(&grad_a);
                        }
                        if let Some(b) = self.tensors.get_mut(&b_id) {
                            b.accumulate_grad(&grad_b);
                        }
                    }
                    OpType::Add => {
                        // C = A + B
                        // dL/dA = dL/dC, dL/dB = dL/dC
                        for &input_id in &node.inputs {
                            if let Some(t) = self.tensors.get_mut(&input_id) {
                                t.accumulate_grad(&grad);
                            }
                        }
                    }
                    OpType::Scale(alpha) => {
                        // B = α * A
                        // dL/dA = α* dL/dB
                        let a_id = node.inputs[0];
                        let grad_a = grad.mapv(|x| x * alpha.conj());
                        if let Some(a) = self.tensors.get_mut(&a_id) {
                            a.accumulate_grad(&grad_a);
                        }
                    }
                    OpType::Conjugate => {
                        // B = A†
                        // dL/dA = (dL/dB)†
                        let a_id = node.inputs[0];
                        let grad_a = grad.t().mapv(|x| x.conj());
                        if let Some(a) = self.tensors.get_mut(&a_id) {
                            a.accumulate_grad(&grad_a);
                        }
                    }
                    OpType::Trace => {
                        // scalar = Tr(A)
                        // dL/dA = dL/d(scalar) * I
                        let a_id = node.inputs[0];
                        if let Some(a) = self.tensors.get_mut(&a_id) {
                            let n = a.data.nrows();
                            let mut grad_a = Array2::zeros((n, n));
                            for i in 0..n {
                                grad_a[[i, i]] = grad[[0, 0]]; // Assuming scalar grad
                            }
                            a.accumulate_grad(&grad_a);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Get tensor by ID
    pub fn get(&self, id: usize) -> Option<&DiffTensor> {
        self.tensors.get(&id)
    }

    /// Get mutable tensor by ID
    pub fn get_mut(&mut self, id: usize) -> Option<&mut DiffTensor> {
        self.tensors.get_mut(&id)
    }

    /// Clear computation graph (keep tensors)
    pub fn clear_graph(&mut self) {
        self.nodes.clear();
    }

    /// Zero all gradients
    pub fn zero_grad(&mut self) {
        for tensor in self.tensors.values_mut() {
            tensor.zero_grad();
        }
    }
}

impl Default for ComputeGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Gradient-based optimizer
pub struct GradientOptimizer {
    learning_rate: f64,
    momentum: f64,
    velocities: HashMap<usize, Array2<Complex64>>,
}

impl GradientOptimizer {
    pub fn new(learning_rate: f64) -> Self {
        Self {
            learning_rate,
            momentum: 0.0,
            velocities: HashMap::new(),
        }
    }

    pub fn with_momentum(mut self, momentum: f64) -> Self {
        self.momentum = momentum;
        self
    }

    /// Update parameters using gradients
    pub fn step(&mut self, graph: &mut ComputeGraph, param_ids: &[usize]) {
        for &id in param_ids {
            if let Some(tensor) = graph.get_mut(id) {
                if let Some(ref grad) = tensor.grad {
                    // Get or create velocity
                    let velocity = self.velocities
                        .entry(id)
                        .or_insert_with(|| Array2::zeros(grad.dim()));
                    
                    // Update velocity: v = momentum * v - lr * grad
                    *velocity = velocity.mapv(|x| x * Complex64::new(self.momentum, 0.0))
                        - grad.mapv(|x| x * Complex64::new(self.learning_rate, 0.0));
                    
                    // Update parameters: θ = θ + v
                    tensor.data = &tensor.data + &*velocity;
                }
            }
        }
    }
}

/// Variational optimization for quantum circuits
pub struct VariationalOptimizer {
    graph: ComputeGraph,
    optimizer: GradientOptimizer,
    param_ids: Vec<usize>,
}

impl VariationalOptimizer {
    pub fn new(learning_rate: f64) -> Self {
        Self {
            graph: ComputeGraph::new(),
            optimizer: GradientOptimizer::new(learning_rate),
            param_ids: Vec::new(),
        }
    }

    /// Add a variational parameter
    pub fn add_parameter(&mut self, data: Array2<Complex64>) -> usize {
        let id = self.graph.tensor(data, true);
        self.param_ids.push(id);
        id
    }

    /// Compute expectation value ⟨ψ|H|ψ⟩ and its gradient
    pub fn expectation_value(
        &mut self,
        state_id: usize,
        hamiltonian_id: usize,
    ) -> Complex64 {
        // ⟨ψ|H|ψ⟩ = Tr(|ψ⟩⟨ψ| H) for pure state
        // For state vector: ψ† H ψ
        
        let psi_dag_id = self.graph.adjoint(state_id);
        let h_psi_id = self.graph.matmul(hamiltonian_id, state_id);
        let result_id = self.graph.matmul(psi_dag_id, h_psi_id);
        
        // Result is 1x1 matrix
        let result = &self.graph.get(result_id).unwrap().data;
        result[[0, 0]]
    }

    /// Optimization step
    pub fn step(&mut self) {
        self.optimizer.step(&mut self.graph, &self.param_ids);
        self.graph.zero_grad();
        self.graph.clear_graph();
    }

    /// Get current parameter values
    pub fn get_parameters(&self) -> Vec<Array2<Complex64>> {
        self.param_ids.iter()
            .filter_map(|&id| self.graph.get(id).map(|t| t.data.clone()))
            .collect()
    }
}

/// Parameter-shift rule for quantum gradients
pub struct ParameterShift;

impl ParameterShift {
    /// Compute gradient using parameter-shift rule
    /// ∂⟨H⟩/∂θ = (⟨H⟩_{θ+π/2} - ⟨H⟩_{θ-π/2}) / 2
    pub fn gradient<F>(
        measure_fn: F,
        params: &[f64],
        param_idx: usize,
    ) -> f64
    where
        F: Fn(&[f64]) -> f64,
    {
        let shift = std::f64::consts::PI / 2.0;
        
        let mut params_plus = params.to_vec();
        params_plus[param_idx] += shift;
        
        let mut params_minus = params.to_vec();
        params_minus[param_idx] -= shift;
        
        (measure_fn(&params_plus) - measure_fn(&params_minus)) / 2.0
    }

    /// Compute full gradient vector
    pub fn full_gradient<F>(
        measure_fn: F,
        params: &[f64],
    ) -> Vec<f64>
    where
        F: Fn(&[f64]) -> f64,
    {
        (0..params.len())
            .map(|i| Self::gradient(&measure_fn, params, i))
            .collect()
    }
}

/// Natural gradient for quantum optimization
pub struct NaturalGradient;

impl NaturalGradient {
    /// Compute quantum Fisher information matrix
    /// F_ij = Re(⟨∂_i ψ|∂_j ψ⟩ - ⟨∂_i ψ|ψ⟩⟨ψ|∂_j ψ⟩)
    pub fn fisher_matrix<F>(
        state_fn: F,
        params: &[f64],
        epsilon: f64,
    ) -> Array2<f64>
    where
        F: Fn(&[f64]) -> Array1<Complex64>,
    {
        let n = params.len();
        let mut fisher = Array2::zeros((n, n));
        
        let psi = state_fn(params);
        
        for i in 0..n {
            let mut params_plus = params.to_vec();
            params_plus[i] += epsilon;
            let mut params_minus = params.to_vec();
            params_minus[i] -= epsilon;
            
            let dpsi_i: Array1<Complex64> = (&state_fn(&params_plus) - &state_fn(&params_minus))
                .mapv(|x| x / Complex64::new(2.0 * epsilon, 0.0));
            
            for j in i..n {
                let mut params_plus_j = params.to_vec();
                params_plus_j[j] += epsilon;
                let mut params_minus_j = params.to_vec();
                params_minus_j[j] -= epsilon;
                
                let dpsi_j: Array1<Complex64> = (&state_fn(&params_plus_j) - &state_fn(&params_minus_j))
                    .mapv(|x| x / Complex64::new(2.0 * epsilon, 0.0));
                
                // ⟨∂_i ψ|∂_j ψ⟩
                let inner1: Complex64 = dpsi_i.iter().zip(dpsi_j.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                // ⟨∂_i ψ|ψ⟩
                let inner2: Complex64 = dpsi_i.iter().zip(psi.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                // ⟨ψ|∂_j ψ⟩
                let inner3: Complex64 = psi.iter().zip(dpsi_j.iter())
                    .map(|(a, b)| a.conj() * b)
                    .sum();
                
                let f_ij = (inner1 - inner2 * inner3).re;
                fisher[[i, j]] = f_ij;
                fisher[[j, i]] = f_ij;
            }
        }
        
        fisher
    }

    /// Compute natural gradient: F^{-1} ∇
    pub fn natural_gradient(
        fisher: &Array2<f64>,
        gradient: &[f64],
        regularization: f64,
    ) -> Vec<f64> {
        let n = fisher.nrows();
        
        // Regularize: F + λI
        let mut f_reg = fisher.clone();
        for i in 0..n {
            f_reg[[i, i]] += regularization;
        }
        
        // Solve F x = g using simple iteration (for small matrices)
        // For production, use proper linear algebra
        let g: Array1<f64> = Array1::from_vec(gradient.to_vec());
        
        // Simple Jacobi iteration
        let mut x = g.clone();
        for _ in 0..100 {
            let mut x_new = Array1::zeros(n);
            for i in 0..n {
                let mut sum = g[i];
                for j in 0..n {
                    if i != j {
                        sum -= f_reg[[i, j]] * x[j];
                    }
                }
                x_new[i] = sum / f_reg[[i, i]];
            }
            x = x_new;
        }
        
        x.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_tensor_creation() {
        let data = Array2::eye(2).mapv(|x| Complex64::new(x, 0.0));
        let tensor = DiffTensor::new(data.clone(), true);
        
        assert!(tensor.requires_grad);
        assert!(tensor.grad.is_none());
    }

    #[test]
    fn test_compute_graph_matmul() {
        let mut graph = ComputeGraph::new();
        
        let a_data = Array2::eye(2).mapv(|x: f64| Complex64::new(x, 0.0));
        let b_data = Array2::eye(2).mapv(|x: f64| Complex64::new(2.0 * x, 0.0));
        
        let a_id = graph.tensor(a_data, true);
        let b_id = graph.tensor(b_data, true);
        let c_id = graph.matmul(a_id, b_id);
        
        let c = graph.get(c_id).unwrap();
        assert!((c.data[[0, 0]].re - 2.0).abs() < 1e-10);
        assert!((c.data[[1, 1]].re - 2.0).abs() < 1e-10);
    }

    #[test]
    fn test_backward_matmul() {
        let mut graph = ComputeGraph::new();
        
        let a_data = Array2::from_shape_vec((2, 2), vec![
            Complex64::new(1.0, 0.0), Complex64::new(2.0, 0.0),
            Complex64::new(3.0, 0.0), Complex64::new(4.0, 0.0),
        ]).unwrap();
        
        let b_data = Array2::eye(2).mapv(|x| Complex64::new(x, 0.0));
        
        let a_id = graph.tensor(a_data, true);
        let b_id = graph.tensor(b_data, true);
        let c_id = graph.matmul(a_id, b_id);
        
        // Backward with identity gradient
        let grad = Array2::eye(2).mapv(|x| Complex64::new(x, 0.0));
        graph.backward(c_id, grad);
        
        // Check gradients exist
        assert!(graph.get(a_id).unwrap().grad.is_some());
        assert!(graph.get(b_id).unwrap().grad.is_some());
    }

    #[test]
    fn test_parameter_shift() {
        // f(θ) = sin(θ), df/dθ = cos(θ)
        let measure_fn = |params: &[f64]| params[0].sin();
        
        let params = vec![0.5];
        let grad = ParameterShift::gradient(measure_fn, &params, 0);
        
        let expected = 0.5_f64.cos();
        assert!((grad - expected).abs() < 0.01, "grad={}, expected={}", grad, expected);
    }

    #[test]
    fn test_optimizer_step() {
        let mut graph = ComputeGraph::new();
        let mut optimizer = GradientOptimizer::new(0.1);
        
        let data = Array2::zeros((2, 2));
        let id = graph.tensor(data, true);
        
        // Set gradient manually
        let grad = Array2::from_elem((2, 2), Complex64::new(1.0, 0.0));
        graph.get_mut(id).unwrap().grad = Some(grad);
        
        optimizer.step(&mut graph, &[id]);
        
        // Parameter should have moved
        let updated = &graph.get(id).unwrap().data;
        assert!((updated[[0, 0]].re + 0.1).abs() < 1e-10);
    }

    #[test]
    fn test_natural_gradient_identity_fisher() {
        // With identity Fisher matrix, natural gradient = gradient
        let fisher = Array2::eye(2);
        let gradient = vec![1.0, 2.0];
        
        let nat_grad = NaturalGradient::natural_gradient(&fisher, &gradient, 0.0);
        
        assert!((nat_grad[0] - 1.0).abs() < 0.1);
        assert!((nat_grad[1] - 2.0).abs() < 0.1);
    }
}
