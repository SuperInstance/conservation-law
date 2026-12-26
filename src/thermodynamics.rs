//! Thermodynamic laws for information systems.
//!
//! - Zeroth law: thermal equilibrium
//! - First law: energy conservation
//! - Second law: entropy increases in isolated systems
//! - Third law: absolute zero unreachable

use crate::law::ConservationLaw;
use serde::{Deserialize, Serialize};

/// Thermodynamic state of an information system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ThermodynamicState {
    pub energy: f64,
    pub entropy: f64,
    pub temperature: f64,
    pub pressure: f64,
}

impl ThermodynamicState {
    pub fn new(energy: f64, entropy: f64, temperature: f64, pressure: f64) -> Self {
        Self {
            energy,
            entropy,
            temperature,
            pressure,
        }
    }

    /// Zeroth law: two systems in equilibrium have the same temperature.
    pub fn in_equilibrium(&self, other: &ThermodynamicState, tolerance: f64) -> bool {
        (self.temperature - other.temperature).abs() < tolerance
    }

    /// Second law: entropy of an isolated system never decreases.
    ///
    /// `false` for fewer than two states: nothing was compared.
    pub fn entropy_increases(history: &[ThermodynamicState]) -> bool {
        history.len() >= 2
            && history
                .windows(2)
                .all(|w| w[1].entropy >= w[0].entropy - 1e-12)
    }

    /// Third law: can we reach absolute zero?
    /// In practice, temperature can approach but never reach 0.
    pub fn approaches_absolute_zero(history: &[ThermodynamicState]) -> bool {
        if history.is_empty() {
            return false;
        }
        let last = history.last().unwrap();
        last.temperature > 0.0 && last.temperature < 1.0
    }

    /// First law: energy is conserved.
    ///
    /// `false` for fewer than two states: nothing was compared.
    pub fn energy_conserved(history: &[ThermodynamicState], tolerance: f64) -> bool {
        if history.len() < 2 {
            return false;
        }
        let initial_energy = history[0].energy;
        history
            .iter()
            .all(|s| (s.energy - initial_energy).abs() < tolerance)
    }

    /// Pressure as resource contention: more agents → more pressure.
    pub fn resource_pressure(resource_usage: f64, resource_capacity: f64) -> f64 {
        if resource_capacity > 0.0 {
            resource_usage / resource_capacity
        } else {
            f64::INFINITY
        }
    }

    /// Temperature as rate of change.
    ///
    /// NaN if `dt` is NaN. A `dt` of (nearly) zero gives 0.0.
    pub fn temperature_from_change(current: f64, previous: f64, dt: f64) -> f64 {
        if dt.is_nan() {
            f64::NAN
        } else if dt.abs() > 1e-12 {
            (current - previous).abs() / dt
        } else {
            0.0
        }
    }

    /// Convert this state into a conservation law (first law).
    pub fn to_conservation_law(&self) -> ConservationLaw {
        use crate::law::Component;
        ConservationLaw::new(
            "Thermodynamic First Law",
            "energy",
            vec![
                Component::generative(
                    "useful_energy",
                    self.energy - self.entropy * self.temperature,
                ),
                Component::entropic("heat", self.entropy * self.temperature),
            ],
            self.energy,
        )
    }

    /// Simulate one time step: entropy always increases.
    pub fn evolve(&self, dt: f64) -> ThermodynamicState {
        let entropy_increase = dt * 0.1; // small but positive
        let new_entropy = self.entropy + entropy_increase;
        let _heat_dissipated = entropy_increase * self.temperature;
        let new_energy = self.energy; // total energy conserved
        let new_temperature = if new_entropy > 0.0 {
            new_energy / new_entropy // simplified
        } else {
            self.temperature
        };
        ThermodynamicState::new(new_energy, new_entropy, new_temperature, self.pressure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zeroth_law_equilibrium() {
        let a = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
        let b = ThermodynamicState::new(200.0, 20.0, 300.0, 2.0);
        assert!(a.in_equilibrium(&b, 0.1));
    }

    #[test]
    fn test_zeroth_law_not_equilibrium() {
        let a = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
        let b = ThermodynamicState::new(100.0, 10.0, 200.0, 1.0);
        assert!(!a.in_equilibrium(&b, 0.1));
    }

    #[test]
    fn test_first_law_energy_conserved() {
        let history = vec![
            ThermodynamicState::new(100.0, 10.0, 300.0, 1.0),
            ThermodynamicState::new(100.0, 11.0, 290.0, 1.0),
            ThermodynamicState::new(100.0, 12.0, 280.0, 1.0),
        ];
        assert!(ThermodynamicState::energy_conserved(&history, 1e-9));
    }

    #[test]
    fn test_second_law_entropy_increases() {
        let history = vec![
            ThermodynamicState::new(100.0, 10.0, 300.0, 1.0),
            ThermodynamicState::new(100.0, 12.0, 290.0, 1.0),
            ThermodynamicState::new(100.0, 15.0, 280.0, 1.0),
        ];
        assert!(ThermodynamicState::entropy_increases(&history));
    }

    #[test]
    fn test_second_law_violated() {
        let history = vec![
            ThermodynamicState::new(100.0, 15.0, 280.0, 1.0),
            ThermodynamicState::new(100.0, 10.0, 300.0, 1.0), // entropy decreased!
        ];
        assert!(!ThermodynamicState::entropy_increases(&history));
    }

    #[test]
    fn test_third_law_absolute_zero() {
        let history = vec![
            ThermodynamicState::new(100.0, 10.0, 10.0, 1.0),
            ThermodynamicState::new(100.0, 15.0, 1.0, 1.0),
            ThermodynamicState::new(100.0, 20.0, 0.5, 1.0),
        ];
        assert!(ThermodynamicState::approaches_absolute_zero(&history));
    }

    #[test]
    fn test_resource_pressure() {
        let p = ThermodynamicState::resource_pressure(80.0, 100.0);
        assert!((p - 0.8).abs() < 1e-9);
    }

    #[test]
    fn test_temperature_from_change() {
        let t = ThermodynamicState::temperature_from_change(110.0, 100.0, 10.0);
        assert!((t - 1.0).abs() < 1e-9);
    }

    #[test]
    fn test_evolution_increases_entropy() {
        let state = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
        let next = state.evolve(1.0);
        assert!(next.entropy > state.entropy);
        assert!((next.energy - state.energy).abs() < 1e-9); // energy conserved
    }

    #[test]
    fn test_to_conservation_law() {
        let state = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
        let law = state.to_conservation_law();
        assert_eq!(law.conserved, "energy");
    }
}
