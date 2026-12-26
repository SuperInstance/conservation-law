//! Automatic invariant detection from time series of system states.
//!
//! Given observations, find quantities that don't change (conserved quantities).

use crate::law::ConservationLaw;
use serde::{Deserialize, Serialize};

/// An invariant detector: finds conserved quantities in time series.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InvariantDetector {
    /// Names of the measured quantities.
    pub labels: Vec<String>,
    /// Time series: each entry is a snapshot of values.
    pub history: Vec<Vec<f64>>,
}

impl InvariantDetector {
    pub fn new(labels: Vec<String>) -> Self {
        Self {
            labels,
            history: Vec::new(),
        }
    }

    pub fn observe(&mut self, values: Vec<f64>) {
        assert_eq!(
            values.len(),
            self.labels.len(),
            "observation length must match labels"
        );
        self.history.push(values);
    }

    /// Find linear combinations that are invariant.
    /// Tests if any individual quantity is conserved.
    pub fn find_single_invariants(&self, tolerance: f64) -> Vec<InvariantResult> {
        let mut results = Vec::new();

        for (col, label) in self.labels.iter().enumerate() {
            let values: Vec<f64> = self.history.iter().map(|row| row[col]).collect();
            if values.len() < 2 {
                continue;
            }
            let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
            let variance: f64 =
                values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64;
            let std_dev = variance.sqrt();

            if std_dev < tolerance {
                results.push(InvariantResult {
                    description: format!("{} = {:.6}", label, mean),
                    mean,
                    std_dev,
                    expression: InvariantExpression::Single {
                        index: col,
                        label: label.clone(),
                    },
                });
            }
        }

        results
    }

    /// Find pairwise sums that are conserved.
    pub fn find_pair_invariants(&self, tolerance: f64) -> Vec<InvariantResult> {
        let mut results = Vec::new();
        let n = self.labels.len();

        for i in 0..n {
            for j in (i + 1)..n {
                let sums: Vec<f64> = self.history.iter().map(|row| row[i] + row[j]).collect();

                if sums.len() < 2 {
                    continue;
                }

                let mean: f64 = sums.iter().sum::<f64>() / sums.len() as f64;
                let variance: f64 =
                    sums.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / sums.len() as f64;
                let std_dev = variance.sqrt();

                if std_dev < tolerance {
                    results.push(InvariantResult {
                        description: format!(
                            "{} + {} = {:.6}",
                            self.labels[i], self.labels[j], mean
                        ),
                        mean,
                        std_dev,
                        expression: InvariantExpression::Pair {
                            indices: (i, j),
                            labels: (self.labels[i].clone(), self.labels[j].clone()),
                        },
                    });
                }
            }
        }

        results
    }

    /// Find the total sum invariant (all quantities summed).
    ///
    /// `None` without at least one quantity and two observations.
    pub fn find_total_invariant(&self, tolerance: f64) -> Option<InvariantResult> {
        if self.history.len() < 2 || self.labels.is_empty() {
            return None;
        }

        let totals: Vec<f64> = self.history.iter().map(|row| row.iter().sum()).collect();

        let mean: f64 = totals.iter().sum::<f64>() / totals.len() as f64;
        let variance: f64 =
            totals.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / totals.len() as f64;
        let std_dev = variance.sqrt();

        if std_dev < tolerance {
            Some(InvariantResult {
                description: format!("Σ all = {:.6}", mean),
                mean,
                std_dev,
                expression: InvariantExpression::Total,
            })
        } else {
            None
        }
    }

    /// Find all invariants.
    pub fn find_all(&self, tolerance: f64) -> Vec<InvariantResult> {
        let mut results = self.find_single_invariants(tolerance);
        results.extend(self.find_pair_invariants(tolerance));
        if let Some(total) = self.find_total_invariant(tolerance) {
            results.push(total);
        }
        results
    }

    /// Convert a total-sum invariant into a ConservationLaw.
    pub fn to_conservation_law(
        &self,
        invariant: &InvariantResult,
        name: &str,
    ) -> Option<ConservationLaw> {
        match &invariant.expression {
            InvariantExpression::Total => {
                use crate::law::Component;
                if let Some(first) = self.history.first() {
                    let components: Vec<Component> = self
                        .labels
                        .iter()
                        .zip(first.iter())
                        .map(|(label, &val)| Component::neutral(label, val))
                        .collect();
                    Some(ConservationLaw::new(
                        name,
                        "total",
                        components,
                        invariant.mean,
                    ))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// An expression describing an invariant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InvariantExpression {
    Single {
        index: usize,
        label: String,
    },
    Pair {
        indices: (usize, usize),
        labels: (String, String),
    },
    Total,
}

/// Result of invariant detection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InvariantResult {
    pub description: String,
    pub mean: f64,
    pub std_dev: f64,
    pub expression: InvariantExpression,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_constant_quantity() {
        let mut det = InvariantDetector::new(vec!["a".into(), "b".into()]);
        // a+b = 100 always, but a varies
        det.observe(vec![60.0, 40.0]);
        det.observe(vec![70.0, 30.0]);
        det.observe(vec![50.0, 50.0]);
        det.observe(vec![55.0, 45.0]);

        let invariants = det.find_all(1e-9);
        // "a" is NOT invariant, "b" is NOT invariant
        // but a + b = 100 IS invariant
        let has_pair = invariants
            .iter()
            .any(|inv| matches!(inv.expression, InvariantExpression::Pair { .. }));
        assert!(has_pair);
    }

    #[test]
    fn test_detect_single_invariant() {
        let mut det = InvariantDetector::new(vec!["x".into(), "y".into(), "z".into()]);
        det.observe(vec![100.0, 50.0, 30.0]);
        det.observe(vec![100.0, 60.0, 25.0]);
        det.observe(vec![100.0, 40.0, 35.0]);

        let invariants = det.find_single_invariants(1e-9);
        assert_eq!(invariants.len(), 1);
        assert_eq!(invariants[0].description, "x = 100.000000");
    }

    #[test]
    fn test_total_invariant() {
        let mut det = InvariantDetector::new(vec!["a".into(), "b".into()]);
        det.observe(vec![60.0, 40.0]);
        det.observe(vec![50.0, 50.0]);
        det.observe(vec![70.0, 30.0]);

        let total = det.find_total_invariant(1e-9).unwrap();
        assert!((total.mean - 100.0).abs() < 1e-9);
    }

    #[test]
    fn test_no_invariant_when_none_exists() {
        let mut det = InvariantDetector::new(vec!["x".into()]);
        det.observe(vec![1.0]);
        det.observe(vec![2.0]);
        det.observe(vec![3.0]);

        let invariants = det.find_single_invariants(1e-9);
        assert!(invariants.is_empty());
    }

    #[test]
    fn test_to_conservation_law() {
        let mut det = InvariantDetector::new(vec!["kinetic".into(), "potential".into()]);
        det.observe(vec![60.0, 40.0]);
        det.observe(vec![50.0, 50.0]);

        let total = det.find_total_invariant(1e-9).unwrap();
        let law = det.to_conservation_law(&total, "Energy").unwrap();
        assert!(law.check(1e-6));
        assert_eq!(law.name, "Energy");
    }
}
