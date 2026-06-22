//! Physical units for quantum systems

use std::fmt;

/// Frequency/energy unit
#[derive(Debug, Clone, Copy)]
pub struct Frequency {
    /// Value in Hz
    hz: f64,
}

impl Frequency {
    /// Create from Hz
    pub fn hz(value: f64) -> Self {
        Self { hz: value }
    }

    /// Create from kHz
    pub fn khz(value: f64) -> Self {
        Self { hz: value * 1e3 }
    }

    /// Create from MHz
    pub fn mhz(value: f64) -> Self {
        Self { hz: value * 1e6 }
    }

    /// Create from GHz
    pub fn ghz(value: f64) -> Self {
        Self { hz: value * 1e9 }
    }

    /// Create from THz
    pub fn thz(value: f64) -> Self {
        Self { hz: value * 1e12 }
    }

    /// Create from wavenumber (cm⁻¹)
    pub fn wavenumber(value: f64) -> Self {
        // ν = c * k, where c = 2.998e10 cm/s
        Self { hz: value * 2.998e10 }
    }

    /// Get value in Hz
    pub fn to_hz(&self) -> f64 {
        self.hz
    }

    /// Get value in MHz
    pub fn to_mhz(&self) -> f64 {
        self.hz / 1e6
    }

    /// Get value in GHz
    pub fn to_ghz(&self) -> f64 {
        self.hz / 1e9
    }

    /// Get angular frequency ω = 2πν
    pub fn to_angular(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.hz
    }
}

impl fmt::Display for Frequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.hz >= 1e12 {
            write!(f, "{:.2} THz", self.hz / 1e12)
        } else if self.hz >= 1e9 {
            write!(f, "{:.2} GHz", self.hz / 1e9)
        } else if self.hz >= 1e6 {
            write!(f, "{:.2} MHz", self.hz / 1e6)
        } else if self.hz >= 1e3 {
            write!(f, "{:.2} kHz", self.hz / 1e3)
        } else {
            write!(f, "{:.2} Hz", self.hz)
        }
    }
}

/// Temperature unit
#[derive(Debug, Clone, Copy)]
pub struct Temperature {
    /// Value in Kelvin
    kelvin: f64,
}

impl Temperature {
    /// Create from Kelvin
    pub fn kelvin(value: f64) -> Self {
        Self { kelvin: value }
    }

    /// Create from milliKelvin
    pub fn mk(value: f64) -> Self {
        Self { kelvin: value * 1e-3 }
    }

    /// Create from microKelvin
    pub fn uk(value: f64) -> Self {
        Self { kelvin: value * 1e-6 }
    }

    /// Get value in Kelvin
    pub fn to_kelvin(&self) -> f64 {
        self.kelvin
    }

    /// Get thermal energy kB*T in Hz
    pub fn to_thermal_frequency(&self) -> Frequency {
        // kB = 1.380649e-23 J/K
        // h = 6.62607e-34 J·s
        // kB*T/h in Hz
        const KB_OVER_H: f64 = 2.0836e10; // Hz/K
        Frequency::hz(KB_OVER_H * self.kelvin)
    }

    /// Get mean thermal photon number for a mode at given frequency
    pub fn thermal_photons(&self, frequency: &Frequency) -> f64 {
        if self.kelvin < 1e-10 {
            return 0.0;
        }
        let x = frequency.to_hz() / self.to_thermal_frequency().to_hz();
        if x > 100.0 {
            0.0
        } else {
            1.0 / (x.exp() - 1.0)
        }
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.kelvin >= 1.0 {
            write!(f, "{:.2} K", self.kelvin)
        } else if self.kelvin >= 1e-3 {
            write!(f, "{:.2} mK", self.kelvin * 1e3)
        } else {
            write!(f, "{:.2} μK", self.kelvin * 1e6)
        }
    }
}
