//! Data export for external visualization tools
//!
//! Exports quantum state data in formats compatible with:
//! - Matplotlib/Python
//! - Plotly
//! - D3.js
//! - ParaView (VTK)

use ndarray::{Array1, Array2};
use num_complex::Complex64;
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

use super::{BlochVector, WignerFunction, EntanglementMap, EvolutionTrajectory};

/// Export format
#[derive(Clone, Copy, Debug)]
pub enum ExportFormat {
    JSON,
    CSV,
    VTK,
    Numpy,
}

/// Bloch sphere data for 3D visualization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlochSphereData {
    pub vectors: Vec<BlochVectorData>,
    pub sphere_wireframe: SphereWireframe,
    pub axis_labels: AxisLabels,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlochVectorData {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub label: Option<String>,
    pub color: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SphereWireframe {
    pub meridians: Vec<Vec<[f64; 3]>>,
    pub parallels: Vec<Vec<[f64; 3]>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AxisLabels {
    pub x_pos: String,
    pub x_neg: String,
    pub y_pos: String,
    pub y_neg: String,
    pub z_pos: String,
    pub z_neg: String,
}

impl BlochSphereData {
    pub fn new() -> Self {
        Self {
            vectors: Vec::new(),
            sphere_wireframe: Self::generate_wireframe(12, 6),
            axis_labels: AxisLabels {
                x_pos: "|+⟩".to_string(),
                x_neg: "|-⟩".to_string(),
                y_pos: "|+i⟩".to_string(),
                y_neg: "|-i⟩".to_string(),
                z_pos: "|0⟩".to_string(),
                z_neg: "|1⟩".to_string(),
            },
        }
    }

    pub fn add_vector(&mut self, bloch: &BlochVector, label: Option<String>, color: Option<String>) {
        self.vectors.push(BlochVectorData {
            x: bloch.x,
            y: bloch.y,
            z: bloch.z,
            label,
            color,
        });
    }

    fn generate_wireframe(n_meridians: usize, n_parallels: usize) -> SphereWireframe {
        use std::f64::consts::PI;
        
        let mut meridians = Vec::new();
        let mut parallels = Vec::new();
        
        // Meridians (longitude lines)
        for i in 0..n_meridians {
            let phi = 2.0 * PI * i as f64 / n_meridians as f64;
            let mut line = Vec::new();
            for j in 0..=20 {
                let theta = PI * j as f64 / 20.0;
                line.push([
                    theta.sin() * phi.cos(),
                    theta.sin() * phi.sin(),
                    theta.cos(),
                ]);
            }
            meridians.push(line);
        }
        
        // Parallels (latitude lines)
        for i in 1..n_parallels {
            let theta = PI * i as f64 / n_parallels as f64;
            let mut line = Vec::new();
            for j in 0..=40 {
                let phi = 2.0 * PI * j as f64 / 40.0;
                line.push([
                    theta.sin() * phi.cos(),
                    theta.sin() * phi.sin(),
                    theta.cos(),
                ]);
            }
            parallels.push(line);
        }
        
        SphereWireframe { meridians, parallels }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Wigner function data for heatmap/surface visualization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WignerData {
    pub x: Vec<f64>,
    pub p: Vec<f64>,
    pub values: Vec<Vec<f64>>,
    pub min_value: f64,
    pub max_value: f64,
    pub has_negativity: bool,
}

impl WignerData {
    pub fn from_wigner(wigner: &WignerFunction) -> Self {
        let n = wigner.resolution;
        let dx = (wigner.x_range.1 - wigner.x_range.0) / n as f64;
        let dp = (wigner.p_range.1 - wigner.p_range.0) / n as f64;
        
        let x: Vec<f64> = (0..n).map(|i| wigner.x_range.0 + (i as f64 + 0.5) * dx).collect();
        let p: Vec<f64> = (0..n).map(|j| wigner.p_range.0 + (j as f64 + 0.5) * dp).collect();
        
        let mut values = Vec::new();
        for i in 0..n {
            let row: Vec<f64> = (0..n).map(|j| wigner.values[[i, j]]).collect();
            values.push(row);
        }
        
        let (min_value, max_value) = wigner.range();
        
        Self {
            x,
            p,
            values,
            min_value,
            max_value,
            has_negativity: wigner.has_negativity(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn to_csv(&self) -> String {
        let mut csv = String::new();
        csv.push_str("x,p,W\n");
        
        for (i, xi) in self.x.iter().enumerate() {
            for (j, pj) in self.p.iter().enumerate() {
                csv.push_str(&format!("{},{},{}\n", xi, pj, self.values[i][j]));
            }
        }
        
        csv
    }
}

/// Entanglement network data for graph visualization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntanglementNetworkData {
    pub nodes: Vec<NetworkNode>,
    pub edges: Vec<NetworkEdge>,
    pub total_entanglement: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkNode {
    pub id: usize,
    pub label: String,
    pub size: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkEdge {
    pub source: usize,
    pub target: usize,
    pub weight: f64,
    pub width: f64,
}

impl EntanglementNetworkData {
    pub fn from_map(emap: &EntanglementMap, labels: Option<Vec<String>>) -> Self {
        let n = emap.n_subsystems;
        
        let nodes: Vec<NetworkNode> = (0..n).map(|i| {
            let label = labels.as_ref()
                .and_then(|l| l.get(i).cloned())
                .unwrap_or_else(|| format!("Q{}", i));
            
            // Node size based on total entanglement with others
            let total: f64 = (0..n).filter(|&j| j != i).map(|j| emap.pairwise[[i, j]]).sum();
            
            NetworkNode {
                id: i,
                label,
                size: 10.0 + total * 20.0,
            }
        }).collect();
        
        let mut edges = Vec::new();
        let max_ent = emap.max_entanglement().max(0.01);
        
        for i in 0..n {
            for j in i+1..n {
                let weight = emap.pairwise[[i, j]];
                if weight > 0.01 {
                    edges.push(NetworkEdge {
                        source: i,
                        target: j,
                        weight,
                        width: 1.0 + (weight / max_ent) * 5.0,
                    });
                }
            }
        }
        
        Self {
            nodes,
            edges,
            total_entanglement: emap.total_entanglement(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Time evolution data for animated visualization
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EvolutionData {
    pub times: Vec<f64>,
    pub observables: HashMap<String, Vec<f64>>,
    pub purity: Vec<f64>,
    pub energy: Option<Vec<f64>>,
}

impl EvolutionData {
    pub fn from_trajectory(traj: &EvolutionTrajectory) -> Self {
        let mut observables = HashMap::new();
        
        for (i, name) in traj.observable_names.iter().enumerate() {
            if i < traj.observables.len() {
                observables.insert(name.clone(), traj.observables[i].clone());
            }
        }
        
        Self {
            times: traj.times.clone(),
            observables,
            purity: traj.purity.clone(),
            energy: traj.energy.clone(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn to_csv(&self) -> String {
        let mut csv = String::new();
        
        // Header
        csv.push_str("time,purity");
        for name in self.observables.keys() {
            csv.push_str(&format!(",{}", name));
        }
        if self.energy.is_some() {
            csv.push_str(",energy");
        }
        csv.push('\n');
        
        // Data rows
        for (i, t) in self.times.iter().enumerate() {
            csv.push_str(&format!("{},{}", t, self.purity.get(i).unwrap_or(&0.0)));
            for values in self.observables.values() {
                csv.push_str(&format!(",{}", values.get(i).unwrap_or(&0.0)));
            }
            if let Some(ref energy) = self.energy {
                csv.push_str(&format!(",{}", energy.get(i).unwrap_or(&0.0)));
            }
            csv.push('\n');
        }
        
        csv
    }
}

/// State vector visualization data
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StateVectorData {
    pub amplitudes: Vec<AmplitudeData>,
    pub basis_labels: Vec<String>,
    pub total_probability: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AmplitudeData {
    pub index: usize,
    pub real: f64,
    pub imag: f64,
    pub magnitude: f64,
    pub phase: f64,
    pub probability: f64,
}

impl StateVectorData {
    pub fn from_state(state: &Array1<Complex64>, n_qubits: Option<usize>) -> Self {
        let dim = state.len();
        let n = n_qubits.unwrap_or_else(|| (dim as f64).log2().ceil() as usize);
        
        let mut amplitudes = Vec::new();
        let mut total_prob = 0.0;
        
        for (i, &amp) in state.iter().enumerate() {
            let prob = amp.norm_sqr();
            total_prob += prob;
            
            amplitudes.push(AmplitudeData {
                index: i,
                real: amp.re,
                imag: amp.im,
                magnitude: amp.norm(),
                phase: amp.arg(),
                probability: prob,
            });
        }
        
        // Generate basis labels
        let basis_labels: Vec<String> = (0..dim).map(|i| {
            format!("|{:0width$b}⟩", i, width = n)
        }).collect();
        
        Self {
            amplitudes,
            basis_labels,
            total_probability: total_prob,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Get only significant amplitudes (above threshold)
    pub fn significant(&self, threshold: f64) -> Vec<&AmplitudeData> {
        self.amplitudes.iter()
            .filter(|a| a.probability > threshold)
            .collect()
    }
}

/// Density matrix visualization data
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DensityMatrixData {
    pub real_part: Vec<Vec<f64>>,
    pub imag_part: Vec<Vec<f64>>,
    pub magnitude: Vec<Vec<f64>>,
    pub dimension: usize,
    pub trace: f64,
    pub purity: f64,
}

impl DensityMatrixData {
    pub fn from_density_matrix(rho: &Array2<Complex64>) -> Self {
        let n = rho.nrows();
        
        let mut real_part = Vec::new();
        let mut imag_part = Vec::new();
        let mut magnitude = Vec::new();
        
        for i in 0..n {
            let mut real_row = Vec::new();
            let mut imag_row = Vec::new();
            let mut mag_row = Vec::new();
            
            for j in 0..n {
                real_row.push(rho[[i, j]].re);
                imag_row.push(rho[[i, j]].im);
                mag_row.push(rho[[i, j]].norm());
            }
            
            real_part.push(real_row);
            imag_part.push(imag_row);
            magnitude.push(mag_row);
        }
        
        // Compute trace
        let trace: f64 = (0..n).map(|i| rho[[i, i]].re).sum();
        
        // Compute purity Tr(ρ²)
        let mut purity = 0.0;
        for i in 0..n {
            for j in 0..n {
                purity += (rho[[i, j]] * rho[[j, i]]).re;
            }
        }
        
        Self {
            real_part,
            imag_part,
            magnitude,
            dimension: n,
            trace,
            purity,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn test_bloch_sphere_data() {
        let mut data = BlochSphereData::new();
        
        let bloch = BlochVector { x: 0.0, y: 0.0, z: 1.0 };
        data.add_vector(&bloch, Some("|0⟩".to_string()), Some("#ff0000".to_string()));
        
        assert_eq!(data.vectors.len(), 1);
        assert!(!data.sphere_wireframe.meridians.is_empty());
        
        let json = data.to_json();
        assert!(json.contains("vectors"));
    }

    #[test]
    fn test_state_vector_data() {
        let state = Array1::from_vec(vec![
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(0.0, 0.0),
            Complex64::new(1.0 / 2.0_f64.sqrt(), 0.0),
        ]);
        
        let data = StateVectorData::from_state(&state, Some(2));
        
        assert_eq!(data.amplitudes.len(), 4);
        assert!((data.total_probability - 1.0).abs() < 1e-10);
        
        let significant = data.significant(0.1);
        assert_eq!(significant.len(), 2);
    }

    #[test]
    fn test_density_matrix_data() {
        let mut rho = Array2::zeros((2, 2));
        rho[[0, 0]] = Complex64::new(0.5, 0.0);
        rho[[1, 1]] = Complex64::new(0.5, 0.0);
        
        let data = DensityMatrixData::from_density_matrix(&rho);
        
        assert_eq!(data.dimension, 2);
        assert!((data.trace - 1.0).abs() < 1e-10);
        assert!((data.purity - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_evolution_data_csv() {
        let mut traj = EvolutionTrajectory::new();
        traj.observable_names = vec!["<X>".to_string()];
        traj.add_point(0.0, vec![0.0], 1.0);
        traj.add_point(0.1, vec![0.5], 0.99);
        
        let data = EvolutionData::from_trajectory(&traj);
        let csv = data.to_csv();
        
        assert!(csv.contains("time,purity"));
        assert!(csv.contains("0.1"));
    }
}
