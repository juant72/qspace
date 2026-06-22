//! Convert AST to QSpace IR

use crate::ast::*;
use qspace_core::ir::*;
use qspace_core::units::{Frequency, Temperature};
use std::collections::HashMap;
use std::time::Duration;

/// Convert a parsed AST to QSpace IR
pub fn ast_to_ir(program: &Program) -> Result<Vec<QSpace>, String> {
    program.spaces.iter()
        .map(convert_space)
        .collect()
}

fn convert_space(ast: &SpaceAst) -> Result<QSpace, String> {
    let mut space = QSpace::new(&ast.name);
    
    // Convert modes
    for mode_ast in &ast.modes {
        space.add_mode(convert_mode(mode_ast)?);
    }
    
    // Convert couplings
    for coupling_ast in &ast.couplings {
        space.add_coupling(convert_coupling(coupling_ast)?);
    }
    
    // Convert environment
    if let Some(env_ast) = &ast.environment {
        space.environment = Some(convert_environment(env_ast)?);
    }
    
    // Convert devices
    for device_ast in &ast.devices {
        space.devices.push(convert_device(device_ast)?);
    }
    
    // Convert initial state
    if let Some(initial_ast) = &ast.initial {
        space.initial_state = Some(convert_initial(initial_ast)?);
    }
    
    // Convert evolution
    if let Some(evolve_ast) = &ast.evolve {
        space.evolution = Some(convert_evolution(evolve_ast)?);
    }
    
    // Convert observables
    for obs_ast in &ast.observables {
        space.observables.push(convert_observable(obs_ast)?);
    }
    
    Ok(space)
}

fn convert_mode(ast: &ModeAst) -> Result<Mode, String> {
    let frequency = extract_frequency(&ast.properties)?;
    
    match &ast.mode_type {
        ModeTypeAst::Bosonic { cutoff } => {
            Ok(Mode::Bosonic {
                name: ast.name.clone(),
                cutoff: *cutoff,
                frequency,
            })
        }
        ModeTypeAst::Spin { numerator, denominator } => {
            Ok(Mode::Spin {
                name: ast.name.clone(),
                spin: Spin { 
                    numerator: *numerator, 
                    denominator: *denominator 
                },
                frequency,
            })
        }
        ModeTypeAst::Fermionic { sites } => {
            Ok(Mode::Fermionic {
                name: ast.name.clone(),
                sites: *sites,
            })
        }
    }
}

fn convert_coupling(ast: &CouplingAst) -> Result<Coupling, String> {
    let coupling_type = match ast.coupling_type.as_str() {
        "dipole" => CouplingType::Dipole,
        "dispersive" => CouplingType::Dispersive,
        "hopping" => CouplingType::Hopping,
        "kerr" => CouplingType::Kerr,
        "cross_kerr" => CouplingType::CrossKerr,
        "heisenberg" => CouplingType::Heisenberg,
        "ising" => CouplingType::Ising,
        "forster" => CouplingType::Forster,
        other => CouplingType::Custom(other.to_string()),
    };
    
    let strength = extract_frequency(&ast.properties)?;
    
    let mut parameters = HashMap::new();
    for prop in &ast.properties {
        if prop.name != "strength" {
            if let ValueAst::Number(n) = &prop.value {
                parameters.insert(prop.name.clone(), *n);
            }
        }
    }
    
    Ok(Coupling {
        coupling_type,
        modes: ast.modes.clone(),
        strength,
        parameters,
    })
}

fn convert_environment(ast: &EnvironmentAst) -> Result<Environment, String> {
    let mut env = Environment::new();
    
    for bath_ast in &ast.baths {
        let bath_type = match bath_ast.bath_type.as_str() {
            "thermal" => {
                let n_th = extract_number(&bath_ast.properties, "n_th").unwrap_or(0.0);
                let kappa = extract_frequency_named(&bath_ast.properties, "kappa")?;
                BathType::Thermal { n_th, kappa }
            }
            "decay" => {
                let gamma = extract_frequency_named(&bath_ast.properties, "gamma")?;
                BathType::Decay { gamma }
            }
            "dephasing" => {
                let gamma_phi = extract_frequency_named(&bath_ast.properties, "gamma_phi")?;
                BathType::Dephasing { gamma_phi }
            }
            "phonon_bath" => {
                let lambda = extract_frequency_named(&bath_ast.properties, "lambda")?;
                let gamma = extract_frequency_named(&bath_ast.properties, "gamma")?;
                let temp = extract_temperature(&bath_ast.properties)?;
                BathType::PhononBath {
                    spectral_density: SpectralDensity::DrudeLorentz,
                    lambda,
                    gamma,
                    temperature: temp,
                }
            }
            _ => return Err(format!("Unknown bath type: {}", bath_ast.bath_type)),
        };
        
        env.baths.push(Bath {
            mode: bath_ast.mode.clone(),
            bath_type,
        });
    }
    
    Ok(env)
}

fn convert_device(ast: &DeviceAst) -> Result<Device, String> {
    Ok(Device {
        name: ast.name.clone(),
        device_type: DeviceType::GenericQubit {
            frequency: extract_frequency(&ast.properties).unwrap_or(Frequency::ghz(5.0)),
            t1: extract_number(&ast.properties, "t1").unwrap_or(50e-6),
            t2: extract_number(&ast.properties, "t2").unwrap_or(30e-6),
        },
        coupled_modes: vec![ast.coupled_mode.clone()],
    })
}

fn convert_initial(ast: &InitialAst) -> Result<InitialState, String> {
    let mut mode_states = HashMap::new();
    
    for state_ast in &ast.states {
        let state = match &state_ast.state {
            StateValueAst::Vacuum => ModeState::Vacuum,
            StateValueAst::Ground => ModeState::Ground,
            StateValueAst::Excited => ModeState::Excited,
            StateValueAst::Fock(n) => ModeState::Fock(*n),
            StateValueAst::Coherent(re, im) => {
                ModeState::Coherent(num_complex::Complex64::new(*re, *im))
            }
            StateValueAst::Thermal(n) => ModeState::Thermal(*n),
        };
        mode_states.insert(state_ast.mode.clone(), state);
    }
    
    Ok(InitialState { mode_states })
}

fn convert_evolution(ast: &EvolveAst) -> Result<Evolution, String> {
    let method_str = extract_string(&ast.properties, "method").unwrap_or("lindblad".to_string());
    
    let method = match method_str.as_str() {
        "schrodinger" => EvolutionMethod::Schrodinger,
        "lindblad" => EvolutionMethod::Lindblad,
        "heom" => {
            let depth = extract_number(&ast.properties, "depth").unwrap_or(5.0) as usize;
            EvolutionMethod::HEOM { depth }
        }
        "monte_carlo" => {
            let trajectories = extract_number(&ast.properties, "trajectories").unwrap_or(1000.0) as usize;
            EvolutionMethod::MonteCarlo { trajectories }
        }
        _ => EvolutionMethod::Lindblad,
    };
    
    let duration_ns = extract_duration_ns(&ast.properties)?;
    let steps = extract_number(&ast.properties, "steps").unwrap_or(1000.0) as usize;
    
    Ok(Evolution {
        method,
        duration: Duration::from_nanos(duration_ns as u64),
        steps,
    })
}

fn convert_observable(ast: &ObservableAst) -> Result<Observable, String> {
    let mode = ast.mode.clone();
    
    match ast.property.as_deref() {
        Some("photon_number") => Ok(Observable::PhotonNumber { mode }),
        Some("population") => Ok(Observable::Population { mode }),
        Some("purity") => Ok(Observable::Purity),
        Some("energy") => Ok(Observable::Energy),
        _ => Ok(Observable::Population { mode }),
    }
}

// Helper functions

fn extract_frequency(props: &[PropertyAst]) -> Result<Frequency, String> {
    extract_frequency_named(props, "frequency")
        .or_else(|_| extract_frequency_named(props, "strength"))
        .or_else(|_| Ok(Frequency::ghz(1.0)))
}

fn extract_frequency_named(props: &[PropertyAst], name: &str) -> Result<Frequency, String> {
    for prop in props {
        if prop.name == name {
            return match &prop.value {
                ValueAst::NumberWithUnit(n, unit) => {
                    let freq = match unit.as_str() {
                        "Hz" => Frequency::hz(*n),
                        "kHz" => Frequency::khz(*n),
                        "MHz" => Frequency::mhz(*n),
                        "GHz" => Frequency::ghz(*n),
                        "THz" => Frequency::thz(*n),
                        _ => Frequency::hz(*n),
                    };
                    Ok(freq)
                }
                ValueAst::Number(n) => Ok(Frequency::hz(*n)),
                _ => Err(format!("Invalid frequency value for {}", name)),
            };
        }
    }
    Err(format!("Property {} not found", name))
}

fn extract_number(props: &[PropertyAst], name: &str) -> Option<f64> {
    for prop in props {
        if prop.name == name {
            return match &prop.value {
                ValueAst::Number(n) => Some(*n),
                ValueAst::NumberWithUnit(n, _) => Some(*n),
                _ => None,
            };
        }
    }
    None
}

fn extract_string(props: &[PropertyAst], name: &str) -> Option<String> {
    for prop in props {
        if prop.name == name {
            return match &prop.value {
                ValueAst::String(s) => Some(s.clone()),
                ValueAst::Identifier(s) => Some(s.clone()),
                _ => None,
            };
        }
    }
    None
}

fn extract_temperature(props: &[PropertyAst]) -> Result<Temperature, String> {
    for prop in props {
        if prop.name == "temperature" {
            return match &prop.value {
                ValueAst::NumberWithUnit(n, unit) => {
                    let temp = match unit.as_str() {
                        "K" => Temperature::kelvin(*n),
                        "mK" => Temperature::mk(*n),
                        _ => Temperature::kelvin(*n),
                    };
                    Ok(temp)
                }
                ValueAst::Number(n) => Ok(Temperature::kelvin(*n)),
                _ => Err("Invalid temperature".into()),
            };
        }
    }
    Ok(Temperature::kelvin(300.0))
}

fn extract_duration_ns(props: &[PropertyAst]) -> Result<f64, String> {
    for prop in props {
        if prop.name == "duration" {
            return match &prop.value {
                ValueAst::NumberWithUnit(n, unit) => {
                    let ns = match unit.as_str() {
                        "ns" => *n,
                        "us" | "μs" => *n * 1000.0,
                        "ms" => *n * 1_000_000.0,
                        "s" => *n * 1_000_000_000.0,
                        _ => *n,
                    };
                    Ok(ns)
                }
                ValueAst::Number(n) => Ok(*n),
                _ => Err("Invalid duration".into()),
            };
        }
    }
    Ok(100.0) // Default 100 ns
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;
    
    #[test]
    fn test_parse_jaynes_cummings() {
        let source = r#"
space jaynes_cummings {
    mode cavity: bosonic(cutoff: 15) {
        frequency: 5.0 GHz
    }
    
    mode atom: spin(1/2) {
        frequency: 4.8 GHz
    }
    
    coupling dipole(cavity, atom) {
        strength: 100 MHz
    }
    
    initial {
        cavity: fock(1)
        atom: excited
    }
    
    evolve {
        method: lindblad
        duration: 100 ns
        steps: 1000
    }
    
    observe {
        cavity.photon_number
        atom.population
    }
}
"#;
        
        let program = parse(source).expect("Parse failed");
        assert_eq!(program.spaces.len(), 1);
        
        let spaces = ast_to_ir(&program).expect("Conversion failed");
        assert_eq!(spaces.len(), 1);
        
        let space = &spaces[0];
        assert_eq!(space.name, "jaynes_cummings");
        assert_eq!(space.modes.len(), 2);
        assert_eq!(space.couplings.len(), 1);
    }
}
