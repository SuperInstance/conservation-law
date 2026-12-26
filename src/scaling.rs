//! Conservation across scales: the same law at different zoom levels.
//!
//! Renormalization group: how laws transform under scaling.
//! Code: function → module → crate → fleet.

use crate::law::{Component, ConservationLaw};
use serde::{Deserialize, Serialize};

/// A level in the scaling hierarchy.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ScaleLevel {
    Function,
    Module,
    Crate,
    Fleet,
    Custom(String),
}

impl ScaleLevel {
    pub fn name(&self) -> &str {
        match self {
            ScaleLevel::Function => "function",
            ScaleLevel::Module => "module",
            ScaleLevel::Crate => "crate",
            ScaleLevel::Fleet => "fleet",
            ScaleLevel::Custom(s) => s,
        }
    }
}

/// A conservation law measured at a specific scale.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScaledLaw {
    pub law: ConservationLaw,
    pub scale: ScaleLevel,
}

impl ScaledLaw {
    pub fn new(law: ConservationLaw, scale: ScaleLevel) -> Self {
        Self { law, scale }
    }
}

/// Results of scaling analysis.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScalingAnalysis {
    pub scaled_laws: Vec<ScaledLaw>,
    pub conserved_at_all_scales: bool,
}

impl ScalingAnalysis {
    /// Analyze whether a conservation law holds across multiple scales.
    ///
    /// With no laws, `conserved_at_all_scales` is `false`.
    pub fn analyze(laws_at_scales: Vec<(ConservationLaw, ScaleLevel)>, tolerance: f64) -> Self {
        let scaled_laws: Vec<ScaledLaw> = laws_at_scales
            .into_iter()
            .map(|(law, scale)| ScaledLaw::new(law, scale))
            .collect();

        let conserved_at_all_scales =
            !scaled_laws.is_empty() && scaled_laws.iter().all(|sl| sl.law.check(tolerance));

        Self {
            scaled_laws,
            conserved_at_all_scales,
        }
    }

    /// Renormalize: aggregate lower-scale laws into a higher-scale law.
    ///
    /// Sums only: residuals of opposite sign cancel, so check each law too.
    /// E.g., aggregate function-level laws into a module-level law.
    pub fn renormalize(
        laws: &[ConservationLaw],
        target_name: &str,
        target_conserved: &str,
    ) -> ConservationLaw {
        let total: f64 = laws.iter().map(|l| l.total).sum();
        let mut components = Vec::new();

        for law in laws {
            for comp in &law.components {
                components.push(Component::new(
                    &format!("{}_{}", law.name, comp.name),
                    comp.value,
                    comp.kind.clone(),
                ));
            }
        }

        ConservationLaw::new(target_name, target_conserved, components, total)
    }

    /// Scale a law from one level to another by a factor.
    ///
    /// The residual is scaled too. A factor of 0 erases it, and a small factor
    /// can push it under the tolerance.
    pub fn scale_law(law: &ConservationLaw, factor: f64, target_scale: ScaleLevel) -> ScaledLaw {
        let scaled_components: Vec<Component> = law
            .components
            .iter()
            .map(|c| Component::new(&c.name, c.value * factor, c.kind.clone()))
            .collect();
        let scaled_total = law.total * factor;
        ScaledLaw::new(
            ConservationLaw::new(&law.name, &law.conserved, scaled_components, scaled_total),
            target_scale,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conservation_at_function_level() {
        let law = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let analysis = ScalingAnalysis::analyze(vec![(law, ScaleLevel::Function)], 1e-9);
        assert!(analysis.conserved_at_all_scales);
    }

    #[test]
    fn test_conservation_across_scales() {
        let func_law = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let module_law = ConservationLaw::code_law(60.0, 40.0, 100.0);
        let crate_law = ConservationLaw::code_law(300.0, 200.0, 500.0);
        let fleet_law = ConservationLaw::code_law(3000.0, 2000.0, 5000.0);

        let analysis = ScalingAnalysis::analyze(
            vec![
                (func_law, ScaleLevel::Function),
                (module_law, ScaleLevel::Module),
                (crate_law, ScaleLevel::Crate),
                (fleet_law, ScaleLevel::Fleet),
            ],
            1e-9,
        );
        assert!(analysis.conserved_at_all_scales);
    }

    #[test]
    fn test_renormalization() {
        let func1 = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let func2 = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let module_law = ScalingAnalysis::renormalize(
            &[func1, func2],
            "Module Conservation",
            "testing_capacity",
        );
        assert!(module_law.check(1e-9));
        assert_eq!(module_law.components.len(), 4); // 2 components per function × 2
    }

    #[test]
    fn test_scale_law_by_factor() {
        let law = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let scaled = ScalingAnalysis::scale_law(&law, 10.0, ScaleLevel::Crate);
        assert!(scaled.law.check(1e-9));
        assert!((scaled.law.total - 500.0).abs() < 1e-9);
        assert_eq!(scaled.scale, ScaleLevel::Crate);
    }

    #[test]
    fn test_broken_at_one_scale() {
        let func_law = ConservationLaw::code_law(30.0, 20.0, 50.0);
        let broken = ConservationLaw::code_law(60.0, 30.0, 100.0); // 90 != 100
        let analysis = ScalingAnalysis::analyze(
            vec![
                (func_law, ScaleLevel::Function),
                (broken, ScaleLevel::Module),
            ],
            1e-9,
        );
        assert!(!analysis.conserved_at_all_scales);
    }
}
