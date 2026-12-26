//! Core conservation law: γ + H = C
//!
//! A conservation law states that the sum of all components (generative + entropic)
//! equals a conserved total quantity.

use serde::{Deserialize, Serialize};

/// Whether a component is generative, entropic, or neutral.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ComponentKind {
    Generative,
    Entropic,
    Neutral,
}

/// A single component of a conservation law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Component {
    pub name: String,
    pub value: f64,
    pub kind: ComponentKind,
}

impl Component {
    pub fn new(name: &str, value: f64, kind: ComponentKind) -> Self {
        Self {
            name: name.to_string(),
            value,
            kind,
        }
    }

    pub fn generative(name: &str, value: f64) -> Self {
        Self::new(name, value, ComponentKind::Generative)
    }

    pub fn entropic(name: &str, value: f64) -> Self {
        Self::new(name, value, ComponentKind::Entropic)
    }

    pub fn neutral(name: &str, value: f64) -> Self {
        Self::new(name, value, ComponentKind::Neutral)
    }
}

/// A conservation law: the sum of components equals a conserved total.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConservationLaw {
    pub name: String,
    pub conserved: String,
    pub components: Vec<Component>,
    pub total: f64,
}

impl ConservationLaw {
    pub fn new(name: &str, conserved: &str, components: Vec<Component>, total: f64) -> Self {
        Self {
            name: name.to_string(),
            conserved: conserved.to_string(),
            components,
            total,
        }
    }

    /// Sum of all component values.
    pub fn component_sum(&self) -> f64 {
        self.components.iter().map(|c| c.value).sum()
    }

    /// Sum of generative components (γ).
    pub fn generative_sum(&self) -> f64 {
        self.components
            .iter()
            .filter(|c| c.kind == ComponentKind::Generative)
            .map(|c| c.value)
            .sum()
    }

    /// Sum of entropic components (H).
    pub fn entropic_sum(&self) -> f64 {
        self.components
            .iter()
            .filter(|c| c.kind == ComponentKind::Entropic)
            .map(|c| c.value)
            .sum()
    }

    /// Check that components sum to the conserved total within tolerance.
    ///
    /// `false` when there are no components, or when the sum, the total or the
    /// tolerance is NaN: nothing was shown to be conserved.
    pub fn check(&self, tolerance: f64) -> bool {
        !self.components.is_empty() && (self.component_sum() - self.total).abs() < tolerance
    }

    /// The residual: how far off the conservation law is.
    pub fn residual(&self) -> f64 {
        self.total - self.component_sum()
    }

    /// γ + H should equal C.
    ///
    /// Neutral components are not part of the sum. `false` when there is no
    /// generative or entropic component, or when any component is not finite.
    pub fn check_meta_law(&self, tolerance: f64) -> bool {
        let measured = self
            .components
            .iter()
            .any(|c| c.kind != ComponentKind::Neutral);
        let finite = self.components.iter().all(|c| c.value.is_finite());
        let gamma = self.generative_sum();
        let h = self.entropic_sum();
        measured && finite && (gamma + h - self.total).abs() < tolerance
    }

    /// Merge another conservation law into this one (same conserved quantity).
    ///
    /// Components are appended and totals are added, so a residual in either
    /// law stays in the result. Residuals of opposite sign cancel. The
    /// `conserved` names are not compared.
    pub fn merge(&mut self, other: &ConservationLaw) {
        self.components.extend(other.components.iter().cloned());
        self.total += other.total;
    }

    /// Create a code conservation law: testing_capacity = features + uncertainty.
    pub fn code_law(features: f64, uncertainty: f64, total_capacity: f64) -> Self {
        Self::new(
            "Code Conservation",
            "testing_capacity",
            vec![
                Component::generative("features", features),
                Component::entropic("uncertainty", uncertainty),
            ],
            total_capacity,
        )
    }

    /// Create a fleet conservation law: bandwidth = signal + noise.
    pub fn fleet_law(signal: f64, noise: f64, total_bandwidth: f64) -> Self {
        Self::new(
            "Fleet Conservation",
            "bandwidth",
            vec![
                Component::generative("signal", signal),
                Component::entropic("noise", noise),
            ],
            total_bandwidth,
        )
    }

    /// Create an agent conservation law: compute = useful_work + waste.
    pub fn agent_law(useful_work: f64, waste: f64, total_compute: f64) -> Self {
        Self::new(
            "Agent Conservation",
            "compute",
            vec![
                Component::generative("useful_work", useful_work),
                Component::entropic("waste", waste),
            ],
            total_compute,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conservation_check_passes() {
        let law = ConservationLaw::code_law(60.0, 40.0, 100.0);
        assert!(law.check(1e-9));
    }

    #[test]
    fn test_conservation_check_fails() {
        let law = ConservationLaw::code_law(60.0, 30.0, 100.0);
        assert!(!law.check(1e-9));
    }

    #[test]
    fn test_meta_law_gamma_plus_h_equals_c() {
        let law = ConservationLaw::code_law(70.0, 30.0, 100.0);
        assert!(law.check_meta_law(1e-9));
    }

    #[test]
    fn test_component_sums() {
        let law = ConservationLaw::new(
            "test",
            "energy",
            vec![
                Component::generative("kinetic", 50.0),
                Component::entropic("heat", 30.0),
                Component::neutral("potential", 20.0),
            ],
            100.0,
        );
        assert!((law.generative_sum() - 50.0).abs() < 1e-9);
        assert!((law.entropic_sum() - 30.0).abs() < 1e-9);
        assert!((law.component_sum() - 100.0).abs() < 1e-9);
    }

    #[test]
    fn test_residual() {
        let law = ConservationLaw::code_law(60.0, 30.0, 100.0);
        assert!((law.residual() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn test_multiple_laws_coexist() {
        let code = ConservationLaw::code_law(60.0, 40.0, 100.0);
        let fleet = ConservationLaw::fleet_law(80.0, 20.0, 100.0);
        let agent = ConservationLaw::agent_law(75.0, 25.0, 100.0);
        assert!(code.check(1e-9));
        assert!(fleet.check(1e-9));
        assert!(agent.check(1e-9));
        // Different conserved quantities
        assert_ne!(code.name, fleet.name);
        assert_ne!(fleet.name, agent.name);
    }

    #[test]
    fn test_fleet_law() {
        let law = ConservationLaw::fleet_law(80.0, 20.0, 100.0);
        assert!(law.check(1e-9));
        assert_eq!(law.conserved, "bandwidth");
    }

    #[test]
    fn test_agent_law() {
        let law = ConservationLaw::agent_law(90.0, 10.0, 100.0);
        assert!(law.check(1e-9));
        assert_eq!(law.conserved, "compute");
    }

    #[test]
    fn test_merge_laws() {
        let mut law1 = ConservationLaw::code_law(60.0, 40.0, 100.0);
        let law2 = ConservationLaw::code_law(30.0, 20.0, 50.0);
        law1.merge(&law2);
        // Should have 4 components now
        assert_eq!(law1.components.len(), 4);
    }

    #[test]
    fn test_tolerance_matters() {
        let law = ConservationLaw::code_law(60.0, 39.999, 100.0);
        assert!(law.check(0.01));
        assert!(!law.check(1e-6));
    }
}
