//! Evolution - Time evolution of quantum states
//!
//! Implements both unitary (closed system) and Lindblad (open system) evolution.

use ndarray::Array2;
use num_complex::Complex64;
use super::state::{QuantumState, MixedState, Operator};
use super::hamiltonian::Hamiltonian;
use super::Environment;
use crate::error::Result;

/// Type of evolution
#[derive(Clone, Debug)]
pub enum EvolutionType {
    /// Unitary evolution (closed system): dρ/dt = -i[H, ρ]
    Unitary,
    /// Lindblad evolution (open system): dρ/dt = -i[H, ρ] + Σ L[ρ]
    Lindblad,
}

/// Evolution operator for quantum states
#[derive(Clone)]
pub struct Evolution {
    /// The Hamiltonian
    hamiltonian: Hamiltonian,
    /// Lindblad operators (if open system)
    lindblad_ops: Vec<(Operator, f64)>,
    /// Type of evolution
    evolution_type: EvolutionType,
}

impl Evolution {
    /// Create unitary evolution
    pub fn unitary(h: &Hamiltonian) -> Self {
        Self {
            hamiltonian: h.clone(),
            lindblad_ops: Vec::new(),
            evolution_type: EvolutionType::Unitary,
        }
    }
    
    /// Create Lindblad evolution
    pub fn lindblad(h: &Hamiltonian, env: &Environment) -> Self {
        Self {
            hamiltonian: h.clone(),
            lindblad_ops: env.lindblad_ops.clone(),
            evolution_type: EvolutionType::Lindblad,
        }
    }
    
    /// Apply evolution for time dt
    pub fn apply(&self, state: &QuantumState, dt: f64) -> Result<QuantumState> {
        match self.evolution_type {
            EvolutionType::Unitary => self.apply_unitary(state, dt),
            EvolutionType::Lindblad => self.apply_lindblad(state, dt),
        }
    }
    
    /// Unitary evolution using RK4
    fn apply_unitary(&self, state: &QuantumState, dt: f64) -> Result<QuantumState> {
        let rho = state.to_density_matrix();
        let h = self.hamiltonian.matrix();
        
        // RK4 for dρ/dt = -i[H, ρ]
        let k1 = self.commutator_derivative(h, &rho);
        
        let rho_temp = &rho + &k1.mapv(|x| x * Complex64::new(dt / 2.0, 0.0));
        let k2 = self.commutator_derivative(h, &rho_temp);
        
        let rho_temp = &rho + &k2.mapv(|x| x * Complex64::new(dt / 2.0, 0.0));
        let k3 = self.commutator_derivative(h, &rho_temp);
        
        let rho_temp = &rho + &k3.mapv(|x| x * Complex64::new(dt, 0.0));
        let k4 = self.commutator_derivative(h, &rho_temp);
        
        let dt_c = Complex64::new(dt, 0.0);
        let six = Complex64::new(6.0, 0.0);
        let two = Complex64::new(2.0, 0.0);
        
        let new_rho = &rho + &((&k1 + &k2.mapv(|x| x * two) + &k3.mapv(|x| x * two) + &k4)
            .mapv(|x| x * dt_c / six));
        
        let normalized = self.normalize_density_matrix(new_rho);
        Ok(QuantumState::mixed(normalized))
    }
    
    /// Lindblad evolution using RK4
    fn apply_lindblad(&self, state: &QuantumState, dt: f64) -> Result<QuantumState> {
        let rho = state.to_density_matrix();
        let h = self.hamiltonian.matrix();
        
        // RK4 for Lindblad equation
        let k1 = self.lindblad_derivative(h, &rho);
        
        let rho_temp = &rho + &k1.mapv(|x| x * Complex64::new(dt / 2.0, 0.0));
        let k2 = self.lindblad_derivative(h, &rho_temp);
        
        let rho_temp = &rho + &k2.mapv(|x| x * Complex64::new(dt / 2.0, 0.0));
        let k3 = self.lindblad_derivative(h, &rho_temp);
        
        let rho_temp = &rho + &k3.mapv(|x| x * Complex64::new(dt, 0.0));
        let k4 = self.lindblad_derivative(h, &rho_temp);
        
        let dt_c = Complex64::new(dt, 0.0);
        let six = Complex64::new(6.0, 0.0);
        let two = Complex64::new(2.0, 0.0);
        
        let new_rho = &rho + &((&k1 + &k2.mapv(|x| x * two) + &k3.mapv(|x| x * two) + &k4)
            .mapv(|x| x * dt_c / six));
        
        let normalized = self.normalize_density_matrix(new_rho);
        Ok(QuantumState::mixed(normalized))
    }
    
    /// Compute -i[H, ρ]
    fn commutator_derivative(&self, h: &Array2<Complex64>, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let h_rho = h.dot(rho);
        let rho_h = rho.dot(h);
        let comm = &h_rho - &rho_h;
        comm.mapv(|x| -Complex64::i() * x)
    }
    
    /// Compute full Lindblad derivative: -i[H, ρ] + Σ γ(LρL† - ½{L†L, ρ})
    fn lindblad_derivative(&self, h: &Array2<Complex64>, rho: &Array2<Complex64>) -> Array2<Complex64> {
        let mut drho = self.commutator_derivative(h, rho);
        
        for (l, rate) in &self.lindblad_ops {
            let l_mat = &l.matrix;
            let l_dag = l_mat.t().mapv(|x| x.conj());
            let l_dag_l = l_dag.dot(l_mat);
            
            // LρL†
            let l_rho_l_dag = l_mat.dot(rho).dot(&l_dag);
            
            // {L†L, ρ} = L†Lρ + ρL†L
            let anticomm = l_dag_l.dot(rho) + rho.dot(&l_dag_l);
            
            // γ(LρL† - ½{L†L, ρ})
            let rate_c = Complex64::new(*rate, 0.0);
            let half = Complex64::new(0.5, 0.0);
            
            drho = drho + (l_rho_l_dag - anticomm.mapv(|x| x * half)).mapv(|x| x * rate_c);
        }
        
        drho
    }
    
    /// Normalize density matrix: Hermitian + Tr = 1
    fn normalize_density_matrix(&self, mut rho: Array2<Complex64>) -> Array2<Complex64> {
        let n = rho.nrows();
        
        // Enforce Hermiticity
        let rho_dag = rho.t().mapv(|x| x.conj());
        rho = (&rho + &rho_dag).mapv(|x| x * Complex64::new(0.5, 0.0));
        
        // Normalize trace
        let trace: Complex64 = (0..n).map(|i| rho[[i, i]]).sum();
        if trace.norm() > 1e-15 {
            rho.mapv_inplace(|x| x / trace);
        }
        
        rho
    }
}

impl std::fmt::Debug for Evolution {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Evolution({:?}, {} Lindblad ops)", 
               self.evolution_type, self.lindblad_ops.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::hamiltonian::HamiltonianBuilder;
    
    #[test]
    fn test_unitary_preserves_purity() {
        let h = HamiltonianBuilder::two_level(1.0);
        let evolution = Evolution::unitary(&h);
        
        let state = QuantumState::vacuum(2);
        let initial_purity = state.purity();
        
        let evolved = evolution.apply(&state, 0.1).unwrap();
        let final_purity = evolved.purity();
        
        // Unitary evolution preserves purity
        assert!((initial_purity - final_purity).abs() < 1e-6);
    }
    
    #[test]
    fn test_unitary_preserves_trace() {
        let h = HamiltonianBuilder::harmonic_oscillator(1.0, 5);
        let evolution = Evolution::unitary(&h);
        
        let state = QuantumState::vacuum(5);
        let evolved = evolution.apply(&state, 1.0).unwrap();
        
        let rho = evolved.to_density_matrix();
        let trace: f64 = (0..5).map(|i| rho[[i, i]].re).sum();
        
        assert!((trace - 1.0).abs() < 1e-10);
    }
}
