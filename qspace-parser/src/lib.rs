//! QWDL Parser
//!
//! Parses QWDL (Quantum World Description Language) files into AST,
//! then converts to QSpace IR.

use pest::Parser;
use pest_derive::Parser as PestParser;
use thiserror::Error;

pub mod ast;
mod convert;

pub use ast::*;
pub use convert::ast_to_ir;

#[derive(PestParser)]
#[grammar = "grammar.pest"]
pub struct QwdlParser;

#[derive(Error, Debug)]
pub enum ParseError {
    #[error("Parse error: {0}")]
    Pest(#[from] pest::error::Error<Rule>),
    #[error("Conversion error: {0}")]
    Conversion(String),
    #[error("Invalid value: {0}")]
    InvalidValue(String),
}

/// Parse a QWDL source string into AST
pub fn parse(source: &str) -> Result<Program, ParseError> {
    let pairs = QwdlParser::parse(Rule::program, source)?;
    
    let mut spaces = Vec::new();
    
    for pair in pairs {
        match pair.as_rule() {
            Rule::program => {
                // Enter the program and find spaces
                for inner_pair in pair.into_inner() {
                    if inner_pair.as_rule() == Rule::space {
                        spaces.push(parse_space(inner_pair)?);
                    }
                }
            }
            Rule::space => {
                spaces.push(parse_space(pair)?);
            }
            Rule::EOI => {}
            _ => {}
        }
    }
    
    Ok(Program { spaces })
}

fn parse_space(pair: pest::iterators::Pair<Rule>) -> Result<SpaceAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let name = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing space name".into()))?
        .as_str()
        .to_string();
    
    let mut space = SpaceAst {
        name,
        modes: Vec::new(),
        couplings: Vec::new(),
        environment: None,
        devices: Vec::new(),
        initial: None,
        evolve: None,
        observables: Vec::new(),
    };
    
    // Parse space_body
    if let Some(body) = inner.next() {
        for item in body.into_inner() {
            match item.as_rule() {
                Rule::mode => space.modes.push(parse_mode(item)?),
                Rule::coupling => space.couplings.push(parse_coupling(item)?),
                Rule::environment => space.environment = Some(parse_environment(item)?),
                Rule::device => space.devices.push(parse_device(item)?),
                Rule::initial => space.initial = Some(parse_initial(item)?),
                Rule::evolve => space.evolve = Some(parse_evolve(item)?),
                Rule::observe => {
                    for obs in parse_observe(item)? {
                        space.observables.push(obs);
                    }
                }
                _ => {}
            }
        }
    }
    
    Ok(space)
}

fn parse_mode(pair: pest::iterators::Pair<Rule>) -> Result<ModeAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let name = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing mode name".into()))?
        .as_str()
        .to_string();
    
    let mode_type_pair = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing mode type".into()))?;
    
    let mode_type = parse_mode_type(mode_type_pair)?;
    
    let mut properties = Vec::new();
    if let Some(body) = inner.next() {
        for prop in body.into_inner() {
            if prop.as_rule() == Rule::property {
                properties.push(parse_property(prop)?);
            }
        }
    }
    
    Ok(ModeAst { name, mode_type, properties })
}

fn parse_mode_type(pair: pest::iterators::Pair<Rule>) -> Result<ModeTypeAst, ParseError> {
    let inner = pair.into_inner().next()
        .ok_or_else(|| ParseError::Conversion("Missing mode type details".into()))?;
    
    match inner.as_rule() {
        Rule::bosonic_type => {
            let cutoff_str = inner.into_inner().next()
                .ok_or_else(|| ParseError::Conversion("Missing cutoff".into()))?
                .as_str();
            let cutoff = cutoff_str.parse()
                .map_err(|_| ParseError::InvalidValue(format!("Invalid cutoff: {}", cutoff_str)))?;
            Ok(ModeTypeAst::Bosonic { cutoff })
        }
        Rule::spin_type => {
            // spin_type contains fraction, which contains two integers
            let frac_pair = inner.into_inner().next()
                .ok_or_else(|| ParseError::Conversion("Missing fraction".into()))?;
            let mut frac = frac_pair.into_inner();
            let num: u32 = frac.next()
                .ok_or_else(|| ParseError::Conversion("Missing numerator".into()))?
                .as_str()
                .parse()
                .map_err(|_| ParseError::InvalidValue("Invalid numerator".into()))?;
            let den: u32 = frac.next()
                .ok_or_else(|| ParseError::Conversion("Missing denominator".into()))?
                .as_str()
                .parse()
                .map_err(|_| ParseError::InvalidValue("Invalid denominator".into()))?;
            Ok(ModeTypeAst::Spin { numerator: num, denominator: den })
        }
        Rule::fermionic_type => {
            let sites_str = inner.into_inner().next()
                .ok_or_else(|| ParseError::Conversion("Missing sites".into()))?
                .as_str();
            let sites = sites_str.parse()
                .map_err(|_| ParseError::InvalidValue(format!("Invalid sites: {}", sites_str)))?;
            Ok(ModeTypeAst::Fermionic { sites })
        }
        _ => Err(ParseError::Conversion("Unknown mode type".into()))
    }
}

fn parse_coupling(pair: pest::iterators::Pair<Rule>) -> Result<CouplingAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let coupling_type = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing coupling type".into()))?
        .as_str()
        .to_string();
    
    let modes_pair = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing coupled modes".into()))?;
    
    let modes: Vec<String> = modes_pair.into_inner()
        .map(|p| p.as_str().to_string())
        .collect();
    
    let mut properties = Vec::new();
    if let Some(body) = inner.next() {
        for prop in body.into_inner() {
            if prop.as_rule() == Rule::property {
                properties.push(parse_property(prop)?);
            }
        }
    }
    
    Ok(CouplingAst { coupling_type, modes, properties })
}

fn parse_environment(pair: pest::iterators::Pair<Rule>) -> Result<EnvironmentAst, ParseError> {
    let mut baths = Vec::new();
    
    for item in pair.into_inner() {
        if item.as_rule() == Rule::bath_rule {
            baths.push(parse_bath_rule(item)?);
        }
    }
    
    Ok(EnvironmentAst { baths })
}

fn parse_bath_rule(pair: pest::iterators::Pair<Rule>) -> Result<BathAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let mode = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing bath mode".into()))?
        .as_str()
        .to_string();
    
    let bath_type = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing bath type".into()))?
        .as_str()
        .to_string();
    
    let mut properties = Vec::new();
    if let Some(props) = inner.next() {
        for prop in props.into_inner() {
            if prop.as_rule() == Rule::property {
                properties.push(parse_property(prop)?);
            }
        }
    }
    
    Ok(BathAst { mode, bath_type, properties })
}

fn parse_device(pair: pest::iterators::Pair<Rule>) -> Result<DeviceAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let name = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing device name".into()))?
        .as_str()
        .to_string();
    
    let device_type = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing device type".into()))?
        .as_str()
        .to_string();
    
    let coupled_mode = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing coupled mode".into()))?
        .as_str()
        .to_string();
    
    let mut properties = Vec::new();
    if let Some(body) = inner.next() {
        for prop in body.into_inner() {
            if prop.as_rule() == Rule::property {
                properties.push(parse_property(prop)?);
            }
        }
    }
    
    Ok(DeviceAst { name, device_type, coupled_mode, properties })
}

fn parse_initial(pair: pest::iterators::Pair<Rule>) -> Result<InitialAst, ParseError> {
    let mut states = Vec::new();
    
    for item in pair.into_inner() {
        if item.as_rule() == Rule::state_assignment {
            states.push(parse_state_assignment(item)?);
        }
    }
    
    Ok(InitialAst { states })
}

fn parse_state_assignment(pair: pest::iterators::Pair<Rule>) -> Result<StateAssignmentAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let mode = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing mode in state".into()))?
        .as_str()
        .to_string();
    
    let state_pair = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing state value".into()))?;
    
    let state = parse_state_value(state_pair)?;
    
    Ok(StateAssignmentAst { mode, state })
}

fn parse_state_value(pair: pest::iterators::Pair<Rule>) -> Result<StateValueAst, ParseError> {
    let text = pair.as_str();
    let inner = pair.into_inner().next();
    
    match inner {
        Some(p) => match p.as_rule() {
            Rule::fock_state => {
                let n: usize = p.into_inner().next()
                    .ok_or_else(|| ParseError::Conversion("Missing Fock number".into()))?
                    .as_str()
                    .parse()
                    .map_err(|_| ParseError::InvalidValue("Invalid Fock number".into()))?;
                Ok(StateValueAst::Fock(n))
            }
            Rule::coherent_state => {
                // Simplified: just parse as real number for now
                let alpha: f64 = p.into_inner().next()
                    .ok_or_else(|| ParseError::Conversion("Missing coherent alpha".into()))?
                    .as_str()
                    .parse()
                    .unwrap_or(0.0);
                Ok(StateValueAst::Coherent(alpha, 0.0))
            }
            Rule::thermal_state => {
                let n: f64 = p.into_inner().next()
                    .ok_or_else(|| ParseError::Conversion("Missing thermal n".into()))?
                    .as_str()
                    .parse()
                    .map_err(|_| ParseError::InvalidValue("Invalid thermal n".into()))?;
                Ok(StateValueAst::Thermal(n))
            }
            _ => Ok(StateValueAst::Vacuum)
        }
        None => {
            match text {
                "vacuum" => Ok(StateValueAst::Vacuum),
                "ground" => Ok(StateValueAst::Ground),
                "excited" => Ok(StateValueAst::Excited),
                _ => Ok(StateValueAst::Vacuum)
            }
        }
    }
}

fn parse_evolve(pair: pest::iterators::Pair<Rule>) -> Result<EvolveAst, ParseError> {
    let mut properties = Vec::new();
    
    if let Some(body) = pair.into_inner().next() {
        for prop in body.into_inner() {
            if prop.as_rule() == Rule::property {
                properties.push(parse_property(prop)?);
            }
        }
    }
    
    Ok(EvolveAst { properties })
}

fn parse_observe(pair: pest::iterators::Pair<Rule>) -> Result<Vec<ObservableAst>, ParseError> {
    let mut observables = Vec::new();
    
    for item in pair.into_inner() {
        if item.as_rule() == Rule::observable {
            let mut parts = item.into_inner();
            let mode = parts.next()
                .map(|p| p.as_str().to_string())
                .unwrap_or_default();
            let property = parts.next()
                .map(|p| p.as_str().to_string());
            
            observables.push(ObservableAst { mode, property });
        }
    }
    
    Ok(observables)
}

fn parse_property(pair: pest::iterators::Pair<Rule>) -> Result<PropertyAst, ParseError> {
    let mut inner = pair.into_inner();
    
    let name = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing property name".into()))?
        .as_str()
        .to_string();
    
    let value_pair = inner.next()
        .ok_or_else(|| ParseError::Conversion("Missing property value".into()))?;
    
    let value = parse_value(value_pair)?;
    
    Ok(PropertyAst { name, value })
}

fn parse_value(pair: pest::iterators::Pair<Rule>) -> Result<ValueAst, ParseError> {
    let inner = pair.into_inner().next()
        .ok_or_else(|| ParseError::Conversion("Missing value".into()))?;
    
    match inner.as_rule() {
        Rule::number_with_unit => {
            let mut parts = inner.into_inner();
            let num: f64 = parts.next()
                .ok_or_else(|| ParseError::Conversion("Missing number".into()))?
                .as_str()
                .parse()
                .map_err(|_| ParseError::InvalidValue("Invalid number".into()))?;
            let unit = parts.next()
                .map(|p| p.as_str().to_string())
                .unwrap_or_default();
            Ok(ValueAst::NumberWithUnit(num, unit))
        }
        Rule::number => {
            let num: f64 = inner.as_str()
                .parse()
                .map_err(|_| ParseError::InvalidValue("Invalid number".into()))?;
            Ok(ValueAst::Number(num))
        }
        Rule::string => {
            let s = inner.as_str();
            // Remove quotes
            let s = s.trim_matches('"').to_string();
            Ok(ValueAst::String(s))
        }
        Rule::identifier => {
            Ok(ValueAst::Identifier(inner.as_str().to_string()))
        }
        _ => Ok(ValueAst::String(inner.as_str().to_string()))
    }
}
