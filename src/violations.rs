//! Violation detection: when conservation breaks, what caused it?

use crate::law::ConservationLaw;
use serde::{Deserialize, Serialize};

/// Why a conservation law was violated.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ViolationCause {
    /// External input: the system isn't actually closed.
    ExternalInput,
    /// Measurement error: sensors are noisy.
    MeasurementError,
    /// Phase transition: temporary violation during a transition.
    PhaseTransition,
    /// Unknown cause.
    Unknown,
}

/// `None` only if there are components and the difference is shown to be
/// within tolerance. A NaN compares false, so it lands on the violation side.
fn violates(law: &ConservationLaw, tolerance: f64) -> bool {
    let within = (law.component_sum() - law.total).abs() <= tolerance;
    law.components.is_empty() || !within
}

/// A detected violation of a conservation law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Violation {
    pub law: String,
    pub expected: f64,
    pub actual: f64,
    pub magnitude: f64,
    pub cause: ViolationCause,
}

impl Violation {
    pub fn new(law: &str, expected: f64, actual: f64, cause: ViolationCause) -> Self {
        let magnitude = (expected - actual).abs();
        Self {
            law: law.to_string(),
            expected,
            actual,
            magnitude,
            cause,
        }
    }

    /// Check a conservation law for violations.
    ///
    /// A law with no components, or with a NaN sum, total or tolerance, is
    /// reported as a violation: it cannot be shown to hold.
    pub fn check_law(law: &ConservationLaw, tolerance: f64) -> Option<Violation> {
        let actual = law.component_sum();
        let expected = law.total;
        if violates(law, tolerance) {
            let magnitude = (expected - actual).abs();
            let relative = if expected.abs() > 1e-12 {
                magnitude / expected.abs()
            } else {
                magnitude
            };
            let cause = if magnitude > expected * 0.5 {
                ViolationCause::ExternalInput
            } else if relative < 1e-6 {
                ViolationCause::MeasurementError
            } else {
                ViolationCause::Unknown
            };
            Some(Violation::new(&law.name, expected, actual, cause))
        } else {
            None
        }
    }

    /// Check a law with a known cause.
    pub fn check_law_with_cause(
        law: &ConservationLaw,
        tolerance: f64,
        cause: ViolationCause,
    ) -> Option<Violation> {
        let actual = law.component_sum();
        let expected = law.total;
        if violates(law, tolerance) {
            Some(Violation::new(&law.name, expected, actual, cause))
        } else {
            None
        }
    }

    /// Detect violations across multiple time steps.
    /// A phase transition shows temporary violation followed by restoration.
    pub fn detect_phase_transition(laws: &[ConservationLaw], tolerance: f64) -> Vec<Violation> {
        let mut violations = Vec::new();
        let mut violated = false;

        for law in laws {
            if let Some(v) = Violation::check_law(law, tolerance) {
                violations.push(v);
                violated = true;
            } else if violated {
                // Conservation restored after violation → phase transition
                if let Some(last) = violations.last_mut() {
                    last.cause = ViolationCause::PhaseTransition;
                }
                violated = false;
            }
        }

        violations
    }

    /// Relative magnitude of violation.
    pub fn relative_magnitude(&self) -> f64 {
        if self.expected.abs() > 1e-12 {
            self.magnitude / self.expected.abs()
        } else {
            self.magnitude
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::ConservationLaw;

    #[test]
    fn test_no_violation() {
        let law = ConservationLaw::code_law(60.0, 40.0, 100.0);
        assert!(Violation::check_law(&law, 1e-9).is_none());
    }

    #[test]
    fn test_violation_detected() {
        let law = ConservationLaw::code_law(60.0, 30.0, 100.0);
        let v = Violation::check_law(&law, 1e-9).unwrap();
        assert_eq!(v.law, "Code Conservation");
        assert!((v.expected - 100.0).abs() < 1e-9);
        assert!((v.actual - 90.0).abs() < 1e-9);
        assert!((v.magnitude - 10.0).abs() < 1e-9);
    }

    #[test]
    fn test_external_input_detection() {
        // Large discrepancy → external input
        let law = ConservationLaw::code_law(10.0, 10.0, 100.0);
        let v = Violation::check_law(&law, 1e-9).unwrap();
        assert_eq!(v.cause, ViolationCause::ExternalInput);
    }

    #[test]
    fn test_measurement_error_detection() {
        // Very small discrepancy → measurement error
        let law = ConservationLaw::code_law(60.0, 39.9999998, 100.0);
        let v = Violation::check_law(&law, 1e-12);
        if let Some(v) = v {
            assert_eq!(v.cause, ViolationCause::MeasurementError);
        }
    }

    #[test]
    fn test_phase_transition_detection() {
        // Series of laws: valid → violated → valid = phase transition
        let laws = vec![
            ConservationLaw::code_law(60.0, 40.0, 100.0), // valid
            ConservationLaw::code_law(60.0, 30.0, 100.0), // violated
            ConservationLaw::code_law(60.0, 40.0, 100.0), // restored
        ];
        let violations = Violation::detect_phase_transition(&laws, 1e-9);
        assert!(!violations.is_empty());
        assert_eq!(violations[0].cause, ViolationCause::PhaseTransition);
    }

    #[test]
    fn test_violation_with_known_cause() {
        let law = ConservationLaw::code_law(50.0, 30.0, 100.0);
        let v = Violation::check_law_with_cause(&law, 1e-9, ViolationCause::ExternalInput);
        assert!(v.is_some());
        assert_eq!(v.unwrap().cause, ViolationCause::ExternalInput);
    }

    #[test]
    fn test_relative_magnitude() {
        let v = Violation::new("test", 100.0, 90.0, ViolationCause::Unknown);
        assert!((v.relative_magnitude() - 0.1).abs() < 1e-9);
    }
}
