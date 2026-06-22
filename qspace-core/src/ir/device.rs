//! Virtual hardware devices

use crate::units::Frequency;

/// A virtual quantum device
#[derive(Debug, Clone)]
pub struct Device {
    /// Device name
    pub name: String,
    /// Device type
    pub device_type: DeviceType,
    /// Mode(s) the device couples to
    pub coupled_modes: Vec<String>,
}

/// Types of quantum devices
#[derive(Debug, Clone)]
pub enum DeviceType {
    /// Transmon superconducting qubit
    Transmon {
        /// Charging energy Ec
        ec: Frequency,
        /// Josephson energy Ej
        ej: Frequency,
        /// Coupling strength to resonator
        coupling: Frequency,
    },
    /// Trapped ion qubit
    TrappedIon {
        /// Ion species
        species: String,
        /// Secular frequency
        secular_frequency: Frequency,
        /// Coupling strength
        coupling: Frequency,
    },
    /// Photonic dual-rail qubit
    DualRail {
        /// Loss per meter
        loss_per_meter: f64,
    },
    /// Generic qubit with specified parameters
    GenericQubit {
        /// Qubit frequency
        frequency: Frequency,
        /// T1 relaxation time (seconds)
        t1: f64,
        /// T2 dephasing time (seconds)
        t2: f64,
    },
}

/// Properties computed from the substrate
#[derive(Debug, Clone, Default)]
pub struct DeviceProperties {
    /// Qubit frequency
    pub frequency: Option<Frequency>,
    /// Anharmonicity
    pub anharmonicity: Option<Frequency>,
    /// T1 relaxation time
    pub t1_seconds: Option<f64>,
    /// T2 dephasing time
    pub t2_seconds: Option<f64>,
    /// Dispersive shift (χ)
    pub dispersive_shift: Option<Frequency>,
}

impl Device {
    /// Create a new transmon device
    pub fn transmon(
        name: impl Into<String>,
        coupled_mode: impl Into<String>,
        ec: Frequency,
        ej: Frequency,
        coupling: Frequency,
    ) -> Self {
        Self {
            name: name.into(),
            device_type: DeviceType::Transmon { ec, ej, coupling },
            coupled_modes: vec![coupled_mode.into()],
        }
    }
}
