//! AST definitions for QWDL

/// A complete QWDL program
#[derive(Debug, Clone)]
pub struct Program {
    pub spaces: Vec<SpaceAst>,
}

/// A space definition
#[derive(Debug, Clone)]
pub struct SpaceAst {
    pub name: String,
    pub modes: Vec<ModeAst>,
    pub couplings: Vec<CouplingAst>,
    pub environment: Option<EnvironmentAst>,
    pub devices: Vec<DeviceAst>,
    pub initial: Option<InitialAst>,
    pub evolve: Option<EvolveAst>,
    pub observables: Vec<ObservableAst>,
}

/// A mode definition
#[derive(Debug, Clone)]
pub struct ModeAst {
    pub name: String,
    pub mode_type: ModeTypeAst,
    pub properties: Vec<PropertyAst>,
}

#[derive(Debug, Clone)]
pub enum ModeTypeAst {
    Bosonic { cutoff: usize },
    Spin { numerator: u32, denominator: u32 },
    Fermionic { sites: usize },
}

/// A coupling definition
#[derive(Debug, Clone)]
pub struct CouplingAst {
    pub coupling_type: String,
    pub modes: Vec<String>,
    pub properties: Vec<PropertyAst>,
}

/// Environment definition
#[derive(Debug, Clone)]
pub struct EnvironmentAst {
    pub baths: Vec<BathAst>,
}

#[derive(Debug, Clone)]
pub struct BathAst {
    pub mode: String,
    pub bath_type: String,
    pub properties: Vec<PropertyAst>,
}

/// Device definition
#[derive(Debug, Clone)]
pub struct DeviceAst {
    pub name: String,
    pub device_type: String,
    pub coupled_mode: String,
    pub properties: Vec<PropertyAst>,
}

/// Initial state
#[derive(Debug, Clone)]
pub struct InitialAst {
    pub states: Vec<StateAssignmentAst>,
}

#[derive(Debug, Clone)]
pub struct StateAssignmentAst {
    pub mode: String,
    pub state: StateValueAst,
}

#[derive(Debug, Clone)]
pub enum StateValueAst {
    Vacuum,
    Ground,
    Excited,
    Fock(usize),
    Coherent(f64, f64), // real, imag
    Thermal(f64),
}

/// Evolution parameters
#[derive(Debug, Clone)]
pub struct EvolveAst {
    pub properties: Vec<PropertyAst>,
}

/// Observable
#[derive(Debug, Clone)]
pub struct ObservableAst {
    pub mode: String,
    pub property: Option<String>,
}

/// A property assignment
#[derive(Debug, Clone)]
pub struct PropertyAst {
    pub name: String,
    pub value: ValueAst,
}

/// A value
#[derive(Debug, Clone)]
pub enum ValueAst {
    Number(f64),
    NumberWithUnit(f64, String),
    String(String),
    Identifier(String),
    Complex(f64, f64),
}
