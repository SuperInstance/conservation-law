//! Noether's theorem for code: every continuous symmetry → conservation law.
//!
//! Symmetry detection → automatic conservation law discovery.

use crate::law::{Component, ConservationLaw};
use serde::{Deserialize, Serialize};

/// A symmetry in the system.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Symmetry {
    /// Time translation: system behavior invariant under t → t + Δt
    TimeTranslation,
    /// Spatial translation: invariant under x → x + Δx
    SpatialTranslation,
    /// Rotation: invariant under rotation by angle θ
    Rotation,
    /// Scale: invariant under scaling by factor λ
    Scale,
    /// Phase: invariant under phase shift φ
    Phase,
    /// Gauge: invariant under gauge transformation
    Gauge,
    /// Custom named symmetry
    Custom(String),
}

impl Symmetry {
    /// The conservation law corresponding to this symmetry (Noether's theorem).
    pub fn conserved_quantity(&self) -> &str {
        match self {
            Symmetry::TimeTranslation => "energy",
            Symmetry::SpatialTranslation => "momentum",
            Symmetry::Rotation => "angular_momentum",
            Symmetry::Scale => "scale_charge",
            Symmetry::Phase => "charge",
            Symmetry::Gauge => "gauge_current",
            Symmetry::Custom(name) => name,
        }
    }

    /// Human-readable description.
    pub fn description(&self) -> &str {
        match self {
            Symmetry::TimeTranslation => "Time invariance → energy conservation",
            Symmetry::SpatialTranslation => "Space invariance → momentum conservation",
            Symmetry::Rotation => "Rotational invariance → angular momentum conservation",
            Symmetry::Scale => "Scale invariance → scale charge conservation",
            Symmetry::Phase => "Phase invariance → charge conservation",
            Symmetry::Gauge => "Gauge invariance → current conservation",
            Symmetry::Custom(s) => s,
        }
    }
}

/// A Noether pair: symmetry ↔ conservation law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NoetherPair {
    pub symmetry: Symmetry,
    pub conservation_law: ConservationLaw,
}

impl NoetherPair {
    pub fn new(symmetry: Symmetry, conservation_law: ConservationLaw) -> Self {
        Self {
            symmetry,
            conservation_law,
        }
    }

    /// Create the canonical Noether pair for time translation → energy conservation.
    pub fn time_energy(kinetic: f64, potential: f64) -> Self {
        let total = kinetic + potential;
        Self::new(
            Symmetry::TimeTranslation,
            ConservationLaw::new(
                "Energy Conservation",
                "energy",
                vec![
                    Component::generative("kinetic", kinetic),
                    Component::generative("potential", potential),
                ],
                total,
            ),
        )
    }

    /// Create the canonical Noether pair for spatial translation → momentum conservation.
    pub fn space_momentum(momentum_x: f64, momentum_y: f64, momentum_z: f64) -> Self {
        let total = momentum_x + momentum_y + momentum_z;
        Self::new(
            Symmetry::SpatialTranslation,
            ConservationLaw::new(
                "Momentum Conservation",
                "momentum",
                vec![
                    Component::neutral("px", momentum_x),
                    Component::neutral("py", momentum_y),
                    Component::neutral("pz", momentum_z),
                ],
                total,
            ),
        )
    }

    /// Create the canonical Noether pair for rotation → angular momentum conservation.
    pub fn rotation_angular_momentum(lx: f64, ly: f64, lz: f64) -> Self {
        let total = lx + ly + lz;
        Self::new(
            Symmetry::Rotation,
            ConservationLaw::new(
                "Angular Momentum Conservation",
                "angular_momentum",
                vec![
                    Component::neutral("Lx", lx),
                    Component::neutral("Ly", ly),
                    Component::neutral("Lz", lz),
                ],
                total,
            ),
        )
    }
}

/// Detect symmetries in a sequence of state values.
/// A symmetry exists when the state is approximately invariant under a transformation.
/// Nothing is reported for fewer than two states, or if any state is NaN or infinite.
pub fn detect_symmetry(states: &[f64], tolerance: f64) -> Vec<Symmetry> {
    let mut symmetries = Vec::new();

    if states.len() < 2 || states.iter().any(|s| !s.is_finite()) {
        return symmetries;
    }

    // Check time-translation: are all values approximately equal?
    let mean: f64 = states.iter().sum::<f64>() / states.len() as f64;
    let max_dev = states
        .iter()
        .map(|s| (s - mean).abs())
        .fold(0.0_f64, f64::max);
    if max_dev < tolerance {
        symmetries.push(Symmetry::TimeTranslation);
    }

    // Check for periodic behavior (phase symmetry) — simple autocorrelation
    if states.len() >= 4 {
        let n = states.len();
        let first_half_mean: f64 = states[..n / 2].iter().sum::<f64>() / (n / 2) as f64;
        let second_half_mean: f64 = states[n / 2..].iter().sum::<f64>() / (n - n / 2) as f64;
        if (first_half_mean - second_half_mean).abs() < tolerance && max_dev >= tolerance {
            // Oscillating but balanced → phase symmetry
            symmetries.push(Symmetry::Phase);
        }
    }

    symmetries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_translation_gives_energy() {
        let pair = NoetherPair::time_energy(60.0, 40.0);
        assert_eq!(pair.symmetry, Symmetry::TimeTranslation);
        assert_eq!(pair.conservation_law.conserved, "energy");
        assert!(pair.conservation_law.check(1e-9));
    }

    #[test]
    fn test_spatial_translation_gives_momentum() {
        let pair = NoetherPair::space_momentum(10.0, 20.0, 30.0);
        assert_eq!(pair.symmetry, Symmetry::SpatialTranslation);
        assert_eq!(pair.conservation_law.conserved, "momentum");
        assert!(pair.conservation_law.check(1e-9));
    }

    #[test]
    fn test_rotation_gives_angular_momentum() {
        let pair = NoetherPair::rotation_angular_momentum(5.0, 10.0, 15.0);
        assert_eq!(pair.symmetry, Symmetry::Rotation);
        assert!(pair.conservation_law.check(1e-9));
    }

    #[test]
    fn test_conserved_quantity_mapping() {
        assert_eq!(Symmetry::TimeTranslation.conserved_quantity(), "energy");
        assert_eq!(
            Symmetry::SpatialTranslation.conserved_quantity(),
            "momentum"
        );
        assert_eq!(Symmetry::Rotation.conserved_quantity(), "angular_momentum");
    }

    #[test]
    fn test_detect_time_symmetry() {
        // Constant sequence → time-translation symmetry
        let states = vec![100.0, 100.0, 100.0, 100.0, 100.0];
        let syms = detect_symmetry(&states, 0.1);
        assert!(syms.contains(&Symmetry::TimeTranslation));
    }

    #[test]
    fn test_detect_no_symmetry() {
        // Strictly increasing → no symmetry
        let states = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let syms = detect_symmetry(&states, 0.1);
        assert!(!syms.contains(&Symmetry::TimeTranslation));
    }
}
