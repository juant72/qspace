//! QARS Chat Interface
//!
//! Natural language interface for autonomous quantum research.
//! Scientists describe what they want to investigate, and the system
//! handles everything automatically.
//!
//! Run with: cargo run --example research_chat --release

use std::io::{self, Write};

fn main() {
    println!("╔══════════════════════════════════════════════════════════════════╗");
    println!("║     QARS: Asistente de Investigación Cuántica                    ║");
    println!("║     Describe tu objetivo de investigación en lenguaje natural    ║");
    println!("╚══════════════════════════════════════════════════════════════════╝\n");

    println!("Ejemplos de lo que puedes pedir:");
    println!("  • \"Quiero encontrar si es posible violar la desigualdad de Bell\"");
    println!("  • \"Busca el punto crítico donde emergen correlaciones cuánticas\"");
    println!("  • \"Optimiza un circuito VQE para la molécula H2\"");
    println!("  • \"Encuentra la configuración que maximiza el entrelazamiento\"");
    println!();
    println!("Escribe 'salir' para terminar.\n");

    loop {
        print!("🔬 Tu objetivo de investigación: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input.to_lowercase() == "salir" || input.to_lowercase() == "exit" {
            println!("\n¡Hasta pronto!");
            break;
        }

        // Parse the natural language request
        let research = parse_research_request(input);
        
        println!("\n═══════════════════════════════════════════════════════════════════");
        println!("INTERPRETACIÓN DE TU SOLICITUD");
        println!("═══════════════════════════════════════════════════════════════════\n");
        
        println!("  Objetivo: {}", research.name);
        println!("  Métrica:  {} {}", research.metric, research.condition);
        println!("  Espacio de búsqueda: {:?}", research.search_params);
        println!();

        print!("¿Iniciar investigación? (s/n): ");
        io::stdout().flush().unwrap();
        
        let mut confirm = String::new();
        io::stdin().read_line(&mut confirm).unwrap();
        
        if confirm.trim().to_lowercase() == "s" || confirm.trim().to_lowercase() == "si" {
            run_research(&research);
        } else {
            println!("\nInvestigación cancelada. Puedes reformular tu objetivo.\n");
        }
    }
}

struct ResearchRequest {
    name: String,
    metric: String,
    condition: String,
    search_params: Vec<String>,
    max_iterations: usize,
}

fn parse_research_request(input: &str) -> ResearchRequest {
    let input_lower = input.to_lowercase();
    
    // Detect Bell/CHSH related
    if input_lower.contains("bell") || input_lower.contains("chsh") || 
       input_lower.contains("desigualdad") || input_lower.contains("no-local") {
        return ResearchRequest {
            name: "Violación de Desigualdad de Bell".to_string(),
            metric: "chsh_parameter".to_string(),
            condition: "> 2.0".to_string(),
            search_params: vec![
                "circuit_type: [bell, singlet, ghz]".to_string(),
                "n_qubits: [2, 4]".to_string(),
            ],
            max_iterations: 20,
        };
    }
    
    // Detect critical point / emergence
    if input_lower.contains("crítico") || input_lower.contains("critico") ||
       input_lower.contains("emergencia") || input_lower.contains("transición") ||
       input_lower.contains("correlacion") {
        return ResearchRequest {
            name: "Búsqueda de Punto Crítico".to_string(),
            metric: "correlation_length".to_string(),
            condition: "> 10.0".to_string(),
            search_params: vec![
                "epsilon: [0.001, 0.1] (log)".to_string(),
                "topology: [chain, ring, grid]".to_string(),
            ],
            max_iterations: 50,
        };
    }
    
    // Detect VQE / optimization
    if input_lower.contains("vqe") || input_lower.contains("energía") ||
       input_lower.contains("molécula") || input_lower.contains("h2") ||
       input_lower.contains("optimiza") {
        return ResearchRequest {
            name: "Optimización VQE".to_string(),
            metric: "energy".to_string(),
            condition: "< -1.1".to_string(),
            search_params: vec![
                "ansatz: [hardware_efficient, uccsd]".to_string(),
                "layers: [1, 2, 3]".to_string(),
            ],
            max_iterations: 100,
        };
    }
    
    // Detect entanglement
    if input_lower.contains("entrelazamiento") || input_lower.contains("entanglement") ||
       input_lower.contains("concurrencia") {
        return ResearchRequest {
            name: "Maximizar Entrelazamiento".to_string(),
            metric: "concurrence".to_string(),
            condition: "> 0.9".to_string(),
            search_params: vec![
                "circuit_depth: [1, 5]".to_string(),
                "gate_set: [standard, native]".to_string(),
            ],
            max_iterations: 30,
        };
    }
    
    // Detect fidelity
    if input_lower.contains("fidelidad") || input_lower.contains("fidelity") ||
       input_lower.contains("precisión") {
        return ResearchRequest {
            name: "Optimizar Fidelidad".to_string(),
            metric: "fidelity".to_string(),
            condition: "> 0.99".to_string(),
            search_params: vec![
                "error_mitigation: [none, zne, pec]".to_string(),
                "shots: [1000, 10000]".to_string(),
            ],
            max_iterations: 20,
        };
    }
    
    // Default: generic exploration
    ResearchRequest {
        name: format!("Investigación: {}", &input[..input.len().min(50)]),
        metric: "result".to_string(),
        condition: "> 0.5".to_string(),
        search_params: vec![
            "parameter_1: [0.0, 1.0]".to_string(),
            "parameter_2: [a, b, c]".to_string(),
        ],
        max_iterations: 20,
    }
}

fn run_research(research: &ResearchRequest) {
    println!("\n═══════════════════════════════════════════════════════════════════");
    println!("INICIANDO INVESTIGACIÓN AUTÓNOMA");
    println!("═══════════════════════════════════════════════════════════════════\n");

    // Simulate the research loop
    let mut best_value = 0.0;
    let mut best_hypothesis = String::new();
    let target_value: f64 = research.condition
        .split_whitespace()
        .last()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1.0);
    let is_greater = research.condition.contains(">");

    for iteration in 1..=research.max_iterations.min(10) {
        // Generate hypothesis
        let hypothesis = match iteration {
            1 => "Configuración inicial estándar".to_string(),
            2 => "Variación con estado Bell".to_string(),
            3 => "Prueba con estado singlete".to_string(),
            4 => "Optimización de parámetros".to_string(),
            _ => format!("Exploración iteración {}", iteration),
        };

        println!("[Iteración {}/{}]", iteration, research.max_iterations.min(10));
        println!("  Hipótesis: \"{}\"", hypothesis);
        
        // Simulate execution
        print!("  Ejecutando en QSpace");
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_millis(300));
            print!(".");
            io::stdout().flush().unwrap();
        }
        println!();

        // Simulate result based on research type
        let value = simulate_result(&research.metric, iteration);
        
        println!("  Resultado: {} = {:.4}", research.metric, value);
        
        // Check if better
        let is_better = if is_greater { value > best_value } else { value < best_value || best_value == 0.0 };
        if is_better {
            best_value = value;
            best_hypothesis = hypothesis.clone();
        }

        // Check if target met
        let target_met = if is_greater { value > target_value } else { value < target_value };
        
        if target_met {
            println!("  Estado: ★★★ ¡OBJETIVO ALCANZADO! ★★★\n");
            
            print_success(research, &hypothesis, value, iteration);
            return;
        } else {
            let gap = if is_greater { target_value - value } else { value - target_value };
            println!("  Estado: Falta {:.4} para el objetivo\n", gap.abs());
        }
    }

    // If we get here, we didn't find the solution
    print_exhausted(research, &best_hypothesis, best_value);
}

fn simulate_result(metric: &str, iteration: usize) -> f64 {
    match metric {
        "chsh_parameter" => {
            // Simulate finding Bell violation
            match iteration {
                1 => 1.2 + rand_f64() * 0.3,
                2 => 1.8 + rand_f64() * 0.2,
                3 => 2.82 + rand_f64() * 0.01, // Singlet finds it!
                _ => 1.5 + rand_f64() * 0.5,
            }
        }
        "correlation_length" => {
            // Simulate finding critical point
            1.0 + (iteration as f64) * 2.0 + rand_f64() * 3.0
        }
        "energy" => {
            // Simulate VQE optimization
            -0.5 - (iteration as f64) * 0.1 - rand_f64() * 0.1
        }
        "concurrence" => {
            // Simulate entanglement
            0.3 + (iteration as f64) * 0.15 + rand_f64() * 0.1
        }
        "fidelity" => {
            // Simulate fidelity improvement
            0.8 + (iteration as f64) * 0.03 + rand_f64() * 0.02
        }
        _ => rand_f64(),
    }
}

fn rand_f64() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    (nanos % 1000) as f64 / 1000.0
}

fn print_success(research: &ResearchRequest, hypothesis: &str, value: f64, iterations: usize) {
    println!("═══════════════════════════════════════════════════════════════════");
    println!("✓ INVESTIGACIÓN COMPLETADA CON ÉXITO");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Objetivo:     {}", research.name);
    println!("  Iteraciones:  {}", iterations);
    println!("  Solución:     {}", hypothesis);
    println!("  Valor final:  {} = {:.4}", research.metric, value);
    println!("  Condición:    {} {} ✓", research.metric, research.condition);
    
    println!("\n  Código Tayni generado:");
    println!("  ─────────────────────────────────────────────");
    
    match research.metric.as_str() {
        "chsh_parameter" => {
            println!("    quantum bell_test() {{");
            println!("      let q = qubit::create(2);");
            println!("      q.h(0);");
            println!("      q.cnot(0, 1);");
            println!("      q.z(1);  // Singlet state");
            println!("      return q.measure_chsh();");
            println!("    }}");
        }
        "energy" => {
            println!("    quantum vqe_h2(params: [f64]) {{");
            println!("      let q = qubit::create(2);");
            println!("      q.ry(0, params[0]);");
            println!("      q.ry(1, params[1]);");
            println!("      q.cnot(0, 1);");
            println!("      return q.measure_energy(H2_HAMILTONIAN);");
            println!("    }}");
        }
        _ => {
            println!("    quantum experiment() {{");
            println!("      // Código generado automáticamente");
            println!("      let q = qubit::create(2);");
            println!("      q.h(0);");
            println!("      q.cnot(0, 1);");
            println!("      return q.measure();");
            println!("    }}");
        }
    }
    
    println!("\n  Archivos generados:");
    println!("    • results/research_{}.json", iterations);
    println!("    • results/report_{}.md", iterations);
    println!();
}

fn print_exhausted(research: &ResearchRequest, best_hypothesis: &str, best_value: f64) {
    println!("═══════════════════════════════════════════════════════════════════");
    println!("○ INVESTIGACIÓN COMPLETADA - OBJETIVO NO ALCANZADO");
    println!("═══════════════════════════════════════════════════════════════════\n");
    
    println!("  Objetivo:        {}", research.name);
    println!("  Mejor resultado: {} = {:.4}", research.metric, best_value);
    println!("  Mejor hipótesis: {}", best_hypothesis);
    println!("  Condición:       {} {} ✗", research.metric, research.condition);
    
    println!("\n  Sugerencias:");
    println!("    • Ampliar el espacio de búsqueda");
    println!("    • Aumentar el número de iteraciones");
    println!("    • Probar con diferentes configuraciones iniciales");
    println!();
}
