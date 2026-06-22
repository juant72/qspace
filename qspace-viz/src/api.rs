//! REST API for visualization server

use axum::{
    extract::{Path, State, Query},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::wigner::{WignerCalculator, WignerFunction};
use crate::render::{ColorMap, render_to_rgb, rgb_to_data_url};

/// Shared application state
pub struct AppState {
    /// Current simulation data
    pub simulation: RwLock<Option<SimulationState>>,
    /// Wigner calculator
    pub wigner_calc: WignerCalculator,
}

/// Current simulation state
pub struct SimulationState {
    /// Space name
    pub name: String,
    /// Mode names
    pub modes: Vec<String>,
    /// Current density matrix (flattened)
    pub rho_data: Vec<f64>,
    /// Dimension
    pub dimension: usize,
    /// Current time
    pub time_ns: f64,
    /// Observables history
    pub history: Vec<TimePoint>,
}

/// A point in time with observable values
#[derive(Clone, Serialize)]
pub struct TimePoint {
    pub time_ns: f64,
    pub observables: std::collections::HashMap<String, f64>,
}

/// Query parameters for Wigner
#[derive(Deserialize)]
pub struct WignerQuery {
    pub mode: Option<usize>,
    pub grid_size: Option<usize>,
    pub range: Option<f64>,
}

/// Response for Wigner function
#[derive(Serialize)]
pub struct WignerResponse {
    pub data: Vec<Vec<f64>>,
    pub x_range: (f64, f64),
    pub p_range: (f64, f64),
    pub min: f64,
    pub max: f64,
    pub is_nonclassical: bool,
    pub negativity: f64,
    pub image_url: String,
}

/// Response for simulation status
#[derive(Serialize)]
pub struct StatusResponse {
    pub running: bool,
    pub name: Option<String>,
    pub modes: Vec<String>,
    pub time_ns: f64,
    pub dimension: usize,
}

/// Response for observables
#[derive(Serialize)]
pub struct ObservablesResponse {
    pub current: std::collections::HashMap<String, f64>,
    pub history: Vec<TimePoint>,
}

/// Create the API router
pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/status", get(get_status))
        .route("/api/wigner", get(get_wigner))
        .route("/api/observables", get(get_observables))
        .route("/api/colormaps", get(get_colormaps))
        .with_state(state)
}

/// GET /api/status - Get simulation status
async fn get_status(
    State(state): State<Arc<AppState>>,
) -> Json<StatusResponse> {
    let sim = state.simulation.read().await;
    
    match sim.as_ref() {
        Some(s) => Json(StatusResponse {
            running: true,
            name: Some(s.name.clone()),
            modes: s.modes.clone(),
            time_ns: s.time_ns,
            dimension: s.dimension,
        }),
        None => Json(StatusResponse {
            running: false,
            name: None,
            modes: vec![],
            time_ns: 0.0,
            dimension: 0,
        }),
    }
}

/// GET /api/wigner - Get Wigner function
async fn get_wigner(
    State(state): State<Arc<AppState>>,
    Query(params): Query<WignerQuery>,
) -> Result<Json<WignerResponse>, StatusCode> {
    let sim = state.simulation.read().await;
    
    let grid_size = params.grid_size.unwrap_or(101);
    let range = params.range.unwrap_or(4.0);
    let calc = WignerCalculator::new(grid_size, range);
    
    // If no simulation, show demo state
    let rho = if let Some(ref s) = *sim {
        // Reconstruct density matrix from simulation
        let dim = s.dimension;
        let mut rho = ndarray::Array2::zeros((dim, dim));
        
        for i in 0..dim {
            for j in 0..dim {
                let idx = i * dim * 2 + j * 2;
                if idx + 1 < s.rho_data.len() {
                    rho[[i, j]] = num_complex::Complex64::new(
                        s.rho_data[idx],
                        s.rho_data[idx + 1],
                    );
                }
            }
        }
        rho
    } else {
        // Demo: show Fock |1⟩ state (has negative Wigner regions)
        let dim = 10;
        let mut rho = ndarray::Array2::zeros((dim, dim));
        rho[[1, 1]] = num_complex::Complex64::new(1.0, 0.0);
        rho
    };
    
    // Compute Wigner function
    let wigner = calc.compute(&rho);
    
    // Render to image
    let colormap = ColorMap::diverging();
    let rgb = render_to_rgb(&wigner.data, &colormap, true);
    let image_url = rgb_to_data_url(&rgb, grid_size, grid_size);
    
    // Convert data to nested vectors
    let data: Vec<Vec<f64>> = (0..grid_size)
        .map(|i| (0..grid_size).map(|j| wigner.data[[i, j]]).collect())
        .collect();
    
    Ok(Json(WignerResponse {
        data,
        x_range: wigner.x_range,
        p_range: wigner.p_range,
        min: wigner.min(),
        max: wigner.max(),
        is_nonclassical: wigner.is_nonclassical(),
        negativity: wigner.negativity(),
        image_url,
    }))
}

/// GET /api/observables - Get observable values
async fn get_observables(
    State(state): State<Arc<AppState>>,
) -> Json<ObservablesResponse> {
    let sim = state.simulation.read().await;
    
    match sim.as_ref() {
        Some(s) => {
            let current = s.history.last()
                .map(|tp| tp.observables.clone())
                .unwrap_or_default();
            
            Json(ObservablesResponse {
                current,
                history: s.history.clone(),
            })
        }
        None => {
            // Return empty data when no simulation
            Json(ObservablesResponse {
                current: std::collections::HashMap::new(),
                history: vec![],
            })
        }
    }
}

/// GET /api/colormaps - Get available color maps
async fn get_colormaps() -> Json<Vec<ColorMap>> {
    Json(vec![
        ColorMap::diverging(),
        ColorMap::viridis(),
        ColorMap::plasma(),
    ])
}
