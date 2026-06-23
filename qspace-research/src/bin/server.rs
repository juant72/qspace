//! QARS HTTP Server
//! 
//! Run with: cargo run --bin qars-server --features server

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{sse::Event, IntoResponse, Sse},
    routing::{get, post},
    Json, Router,
};
use std::{collections::HashMap, convert::Infallible, sync::Arc, time::Duration};
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

use qspace_research::{
    api::{
        interpret_query, InterpretedQuery, ResearchRequest, ResearchResponse, ResearchStatus,
        SessionStatus, Progress, BestResult, StatusMessage, MessageLevel, SuccessResult,
    },
    AutonomousResearch, ResearchResult, SessionConfig,
};

type Sessions = Arc<RwLock<HashMap<String, SessionState>>>;

struct SessionState {
    status: ResearchStatus,
    result: Option<ResearchResult>,
}

#[derive(Clone)]
struct AppState {
    sessions: Sessions,
}

#[tokio::main]
async fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║           QARS - Quantum Autonomous Research Server              ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");
    
    let state = AppState {
        sessions: Arc::new(RwLock::new(HashMap::new())),
    };
    
    // Determine static files path
    let static_path = if std::path::Path::new("static").exists() {
        "static"
    } else if std::path::Path::new("qspace-research/static").exists() {
        "qspace-research/static"
    } else {
        // Fallback: look relative to executable
        "static"
    };
    
    let app = Router::new()
        // API routes
        .route("/api/research", post(start_research))
        .route("/api/research/:id", get(get_status))
        .route("/api/research/:id/stream", get(stream_progress))
        .route("/api/interpret", post(interpret))
        .route("/api/ask", post(ask_quantum))
        .route("/api/health", get(health))
        // Serve static files for web UI
        .nest_service("/", ServeDir::new(static_path))
        .layer(CorsLayer::permissive())
        .with_state(state);
    
    let addr = "0.0.0.0:8080";
    println!("🚀 Server running at http://localhost:8080");
    println!("📖 API docs at http://localhost:8080/api");
    println!("🌐 Web UI at http://localhost:8080\n");
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// POST /api/research - Start a new research session
async fn start_research(
    State(state): State<AppState>,
    Json(request): Json<ResearchRequest>,
) -> impl IntoResponse {
    let session_id = uuid::Uuid::new_v4().to_string();
    
    // Interpret query if provided
    let objective = if let Some(query) = &request.query {
        let interpreted = interpret_query(query);
        interpreted.objective
    } else if let Some(obj) = request.objective {
        obj
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": "Either 'query' or 'objective' must be provided"
            })),
        ).into_response();
    };
    
    // Initialize session state
    let initial_status = ResearchStatus {
        session_id: session_id.clone(),
        status: SessionStatus::Pending,
        progress: Progress {
            iteration: 0,
            max_iterations: request.config.max_iterations.unwrap_or(20),
            percent: 0.0,
            elapsed_seconds: 0.0,
        },
        current_best: None,
        messages: vec![StatusMessage {
            timestamp: chrono::Utc::now().to_rfc3339(),
            level: MessageLevel::Info,
            content: format!("Research session started: {}", objective.name),
        }],
    };
    
    {
        let mut sessions = state.sessions.write().await;
        sessions.insert(session_id.clone(), SessionState {
            status: initial_status.clone(),
            result: None,
        });
    }
    
    // Spawn research task
    let sessions = state.sessions.clone();
    let sid = session_id.clone();
    let max_iter = request.config.max_iterations.unwrap_or(20);
    
    tokio::spawn(async move {
        run_research(sessions, sid, objective, max_iter).await;
    });
    
    (StatusCode::ACCEPTED, Json(serde_json::json!({
        "session_id": session_id,
        "status": "pending",
        "message": "Research session started"
    }))).into_response()
}

async fn run_research(
    sessions: Sessions,
    session_id: String,
    objective: qspace_research::ResearchObjective,
    max_iterations: usize,
) {
    // Update status to running
    {
        let mut sessions = sessions.write().await;
        if let Some(session) = sessions.get_mut(&session_id) {
            session.status.status = SessionStatus::Running;
            session.status.messages.push(StatusMessage {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: MessageLevel::Info,
                content: "Starting autonomous research loop...".to_string(),
            });
        }
    }
    
    let start_time = std::time::Instant::now();
    
    // Simulate research iterations
    for i in 1..=max_iterations {
        tokio::time::sleep(Duration::from_millis(500)).await;
        
        let progress = (i as f64 / max_iterations as f64) * 100.0;
        let metric_value = simulate_metric(&objective, i);
        
        {
            let mut sessions = sessions.write().await;
            if let Some(session) = sessions.get_mut(&session_id) {
                session.status.progress = Progress {
                    iteration: i,
                    max_iterations,
                    percent: progress,
                    elapsed_seconds: start_time.elapsed().as_secs_f64(),
                };
                
                session.status.current_best = Some(BestResult {
                    metric_name: objective.target.metric.clone(),
                    metric_value,
                    hypothesis: format!("Hypothesis {}: Testing configuration variant", i),
                    code_snippet: format!("// Iteration {} code\nlet state = singlet();", i),
                });
                
                session.status.messages.push(StatusMessage {
                    timestamp: chrono::Utc::now().to_rfc3339(),
                    level: MessageLevel::Progress,
                    content: format!("Iteration {}/{}: {} = {:.4}", i, max_iterations, objective.target.metric, metric_value),
                });
                
                // Check if target met
                if check_target_met(&objective, metric_value) {
                    session.status.status = SessionStatus::Success;
                    session.status.messages.push(StatusMessage {
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        level: MessageLevel::Result,
                        content: format!("🎉 Target met! {} = {:.4}", objective.target.metric, metric_value),
                    });
                    return;
                }
            }
        }
    }
    
    // Mark as exhausted
    {
        let mut sessions = sessions.write().await;
        if let Some(session) = sessions.get_mut(&session_id) {
            session.status.status = SessionStatus::Exhausted;
            session.status.messages.push(StatusMessage {
                timestamp: chrono::Utc::now().to_rfc3339(),
                level: MessageLevel::Warning,
                content: "Search space exhausted without finding solution".to_string(),
            });
        }
    }
}

fn simulate_metric(objective: &qspace_research::ResearchObjective, iteration: usize) -> f64 {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    
    match objective.target.metric.as_str() {
        "chsh" => {
            // Simulate approaching Bell violation
            let base = 1.8 + (iteration as f64 * 0.05);
            base + rng.gen_range(-0.1..0.1)
        }
        "energy" => {
            // Simulate VQE convergence
            -0.5 - (iteration as f64 * 0.05) + rng.gen_range(-0.02..0.02)
        }
        _ => {
            0.7 + (iteration as f64 * 0.02) + rng.gen_range(-0.05..0.05)
        }
    }
}

fn check_target_met(objective: &qspace_research::ResearchObjective, value: f64) -> bool {
    objective.target.is_met(value)
}

/// GET /api/research/:id - Get research status
async fn get_status(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> impl IntoResponse {
    let sessions = state.sessions.read().await;
    
    if let Some(session) = sessions.get(&session_id) {
        Json(serde_json::to_value(&session.status).unwrap()).into_response()
    } else {
        (StatusCode::NOT_FOUND, Json(serde_json::json!({
            "error": "Session not found"
        }))).into_response()
    }
}

/// GET /api/research/:id/stream - Stream progress updates (SSE)
async fn stream_progress(
    State(state): State<AppState>,
    Path(session_id): Path<String>,
) -> Sse<impl futures::Stream<Item = Result<Event, Infallible>>> {
    let stream = async_stream::stream! {
        loop {
            let status = {
                let sessions = state.sessions.read().await;
                sessions.get(&session_id).map(|s| s.status.clone())
            };
            
            if let Some(status) = status {
                let data = serde_json::to_string(&status).unwrap();
                yield Ok(Event::default().data(data));
                
                if matches!(status.status, SessionStatus::Success | SessionStatus::Exhausted | SessionStatus::Error) {
                    break;
                }
            } else {
                yield Ok(Event::default().data(r#"{"error": "Session not found"}"#));
                break;
            }
            
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    };
    
    Sse::new(stream)
}

/// POST /api/interpret - Interpret natural language query
async fn interpret(
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let query = payload.get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    
    let interpreted = interpret_query(query);
    Json(serde_json::to_value(&interpreted).unwrap())
}

/// POST /api/ask - Ask any quantum question using LLM and execute on QSpace
async fn ask_quantum(
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    let query = payload.get("query")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    
    let execute = payload.get("execute")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    
    if query.is_empty() {
        return Json(serde_json::json!({
            "error": "Query is required"
        }));
    }
    
    // Call Ollama with DeepSeek
    let client = reqwest::Client::new();
    
    let system_prompt = r#"Eres un experto en computación cuántica. Tu trabajo es:
1. Entender la pregunta del usuario sobre física cuántica o computación cuántica
2. Generar código Tayni válido para QSpace
3. Explicar qué hace el código y qué resultado se espera

IMPORTANTE: El código Tayni debe seguir esta sintaxis exacta:
- qreg q[n]; para declarar n qubits
- h q[i]; para Hadamard
- x q[i]; para Pauli-X
- y q[i]; para Pauli-Y  
- z q[i]; para Pauli-Z
- cx q[i], q[j]; para CNOT (control i, target j)
- cz q[i], q[j]; para CZ
- rx(angle) q[i]; para rotación X
- ry(angle) q[i]; para rotación Y
- rz(angle) q[i]; para rotación Z
- s q[i]; para puerta S
- t q[i]; para puerta T

Formato de respuesta JSON:
{
    "understanding": "Tu interpretación de la pregunta",
    "num_qubits": 2,
    "code": "qreg q[2];\nh q[0];\ncx q[0], q[1];",
    "explanation": "Explicación del código",
    "expected_result": "Descripción del resultado esperado"
}"#;

    let request_body = serde_json::json!({
        "model": "deepseek-coder-v2:16b",
        "prompt": query,
        "system": system_prompt,
        "stream": false,
        "format": "json"
    });
    
    match client.post("http://localhost:11434/api/generate")
        .json(&request_body)
        .timeout(std::time::Duration::from_secs(120))
        .send()
        .await 
    {
        Ok(response) => {
            if let Ok(data) = response.json::<serde_json::Value>().await {
                let llm_response = data.get("response")
                    .and_then(|v| v.as_str())
                    .unwrap_or("{}");
                
                // Try to parse as JSON
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(llm_response) {
                    // Execute the code if requested
                    let execution_result = if execute {
                        if let Some(code) = parsed.get("code").and_then(|v| v.as_str()) {
                            let num_qubits = parsed.get("num_qubits")
                                .and_then(|v| v.as_u64())
                                .unwrap_or(2) as usize;
                            
                            let mut executor = qspace_research::qspace_executor::QSpaceExecutor::new(num_qubits);
                            let result = executor.execute(code);
                            Some(serde_json::to_value(&result).unwrap_or(serde_json::json!(null)))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    
                    Json(serde_json::json!({
                        "success": true,
                        "query": query,
                        "response": parsed,
                        "execution": execution_result
                    }))
                } else {
                    Json(serde_json::json!({
                        "success": true,
                        "query": query,
                        "response": {
                            "raw": llm_response
                        },
                        "execution": null
                    }))
                }
            } else {
                Json(serde_json::json!({
                    "error": "Failed to parse LLM response"
                }))
            }
        }
        Err(e) => {
            Json(serde_json::json!({
                "error": format!("LLM request failed: {}. Make sure Ollama is running.", e)
            }))
        }
    }
}

/// GET /api/health - Health check
async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "QARS",
        "version": "0.1.0"
    }))
}
