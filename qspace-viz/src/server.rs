//! Visualization web server

use axum::Router;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

use crate::api::{create_router, AppState, SimulationState};
use crate::wigner::WignerCalculator;

/// Visualization server
pub struct VizServer {
    /// Server address
    addr: SocketAddr,
    /// Application state
    state: Arc<AppState>,
}

impl VizServer {
    /// Create a new visualization server
    pub fn new(port: u16) -> Self {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        
        let state = Arc::new(AppState {
            simulation: RwLock::new(None),
            wigner_calc: WignerCalculator::new(51, 4.0),
        });
        
        Self { addr, state }
    }
    
    /// Get a handle to update simulation state
    pub fn state_handle(&self) -> Arc<AppState> {
        Arc::clone(&self.state)
    }
    
    /// Run the server
    pub async fn run(self) -> anyhow::Result<()> {
        // CORS layer for development
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
        
        // API routes
        let api = create_router(Arc::clone(&self.state));
        
        // Static files (for web UI)
        let static_files = ServeDir::new("qspace-viz/static");
        
        // Combined router - merge API routes instead of nesting at root
        let app = api
            .fallback_service(static_files)
            .layer(cors);
        
        tracing::info!("Starting visualization server at http://{}", self.addr);
        
        let listener = tokio::net::TcpListener::bind(self.addr).await?;
        axum::serve(listener, app).await?;
        
        Ok(())
    }
}

/// Update simulation state from a running simulation
pub async fn update_simulation(
    state: &Arc<AppState>,
    name: String,
    modes: Vec<String>,
    rho: &ndarray::Array2<num_complex::Complex64>,
    time_ns: f64,
    observables: std::collections::HashMap<String, f64>,
) {
    let dim = rho.nrows();
    
    // Flatten density matrix to real values (re, im pairs)
    let mut rho_data = Vec::with_capacity(dim * dim * 2);
    for i in 0..dim {
        for j in 0..dim {
            rho_data.push(rho[[i, j]].re);
            rho_data.push(rho[[i, j]].im);
        }
    }
    
    let time_point = crate::api::TimePoint {
        time_ns,
        observables: observables.clone(),
    };
    
    let mut sim = state.simulation.write().await;
    
    if let Some(ref mut s) = *sim {
        s.rho_data = rho_data;
        s.time_ns = time_ns;
        s.history.push(time_point);
    } else {
        *sim = Some(SimulationState {
            name,
            modes,
            rho_data,
            dimension: dim,
            time_ns,
            history: vec![time_point],
        });
    }
}
