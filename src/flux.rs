//! Flux between components: how the conserved quantity flows.
//!
//! Kirchhoff's current law analog: total flux in = total flux out at each node.

use crate::law::ConservationLaw;
use serde::{Deserialize, Serialize};

/// A flux of the conserved quantity from source to sink.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Flux {
    /// Index of the source component.
    pub source: usize,
    /// Index of the sink component.
    pub sink: usize,
    /// Rate of flux.
    pub rate: f64,
    /// Name of the conservation law this flux belongs to.
    pub law_name: String,
}

impl Flux {
    pub fn new(source: usize, sink: usize, rate: f64, law_name: &str) -> Self {
        Self {
            source,
            sink,
            rate,
            law_name: law_name.to_string(),
        }
    }
}

/// A flux network: a collection of fluxes for a conservation law.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FluxNetwork {
    pub law_name: String,
    pub fluxes: Vec<Flux>,
    pub num_nodes: usize,
}

impl FluxNetwork {
    pub fn new(law_name: &str, num_nodes: usize) -> Self {
        Self {
            law_name: law_name.to_string(),
            fluxes: Vec::new(),
            num_nodes,
        }
    }

    pub fn add_flux(&mut self, source: usize, sink: usize, rate: f64) {
        self.fluxes
            .push(Flux::new(source, sink, rate, &self.law_name));
    }

    /// Total flux into a node.
    pub fn flux_in(&self, node: usize) -> f64 {
        self.fluxes
            .iter()
            .filter(|f| f.sink == node)
            .map(|f| f.rate)
            .sum()
    }

    /// Total flux out of a node.
    pub fn flux_out(&self, node: usize) -> f64 {
        self.fluxes
            .iter()
            .filter(|f| f.source == node)
            .map(|f| f.rate)
            .sum()
    }

    /// Check Kirchhoff's current law at a node: flux_in == flux_out.
    ///
    /// `false` for a node that no flux touches, including one that does not
    /// exist.
    pub fn check_node(&self, node: usize, tolerance: f64) -> bool {
        let touched = self
            .fluxes
            .iter()
            .any(|f| f.source == node || f.sink == node);
        touched && (self.flux_in(node) - self.flux_out(node)).abs() < tolerance
    }

    /// Check Kirchhoff at every node. Sources and sinks are included, and are
    /// expected to come out unbalanced.
    pub fn check_internal_nodes(&self, tolerance: f64) -> Vec<(usize, bool)> {
        (0..self.num_nodes)
            .map(|node| (node, self.check_node(node, tolerance)))
            .collect()
    }

    /// Total flux in the network.
    pub fn total_flux(&self) -> f64 {
        self.fluxes.iter().map(|f| f.rate).sum()
    }

    /// Build a flux network from a conservation law.
    /// Each component is a node, with flux proportional to its value.
    pub fn from_law(law: &ConservationLaw) -> Self {
        let mut net = FluxNetwork::new(&law.name, law.components.len());
        // Flux from generative components to entropic ones
        let gen_indices: Vec<usize> = law
            .components
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == crate::law::ComponentKind::Generative)
            .map(|(i, _)| i)
            .collect();
        let ent_indices: Vec<usize> = law
            .components
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind == crate::law::ComponentKind::Entropic)
            .map(|(i, _)| i)
            .collect();

        if !gen_indices.is_empty() && !ent_indices.is_empty() {
            let total_gen: f64 = gen_indices.iter().map(|&i| law.components[i].value).sum();
            let total_ent: f64 = ent_indices.iter().map(|&i| law.components[i].value).sum();
            let flux_rate = total_gen.min(total_ent);

            for &g in &gen_indices {
                for &e in &ent_indices {
                    let g_frac = law.components[g].value / total_gen;
                    let e_frac = law.components[e].value / total_ent;
                    let rate = flux_rate * g_frac * e_frac;
                    if rate > 1e-12 {
                        net.add_flux(g, e, rate);
                    }
                }
            }
        }
        net
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::law::ConservationLaw;

    #[test]
    fn test_kirchhoff_balanced() {
        let mut net = FluxNetwork::new("test", 3);
        // 0 -> 1 (rate 5), 1 -> 2 (rate 5)
        net.add_flux(0, 1, 5.0);
        net.add_flux(1, 2, 5.0);
        // Node 1: in=5, out=5 → balanced
        assert!(net.check_node(1, 1e-9));
    }

    #[test]
    fn test_kirchhoff_unbalanced() {
        let mut net = FluxNetwork::new("test", 3);
        net.add_flux(0, 1, 5.0);
        net.add_flux(1, 2, 3.0);
        // Node 1: in=5, out=3 → unbalanced
        assert!(!net.check_node(1, 1e-9));
    }

    #[test]
    fn test_flux_in_out() {
        let mut net = FluxNetwork::new("test", 4);
        net.add_flux(0, 1, 3.0);
        net.add_flux(2, 1, 2.0);
        net.add_flux(1, 3, 4.0);
        assert!((net.flux_in(1) - 5.0).abs() < 1e-9);
        assert!((net.flux_out(1) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn test_network_from_law() {
        let law = ConservationLaw::code_law(60.0, 40.0, 100.0);
        let net = FluxNetwork::from_law(&law);
        assert!(!net.fluxes.is_empty());
    }

    #[test]
    fn test_total_flux() {
        let mut net = FluxNetwork::new("test", 3);
        net.add_flux(0, 1, 10.0);
        net.add_flux(1, 2, 10.0);
        assert!((net.total_flux() - 20.0).abs() < 1e-9);
    }

    #[test]
    fn test_check_internal_nodes() {
        let mut net = FluxNetwork::new("test", 4);
        // Balanced path: 0→1→2→3 each rate 7
        net.add_flux(0, 1, 7.0);
        net.add_flux(1, 2, 7.0);
        net.add_flux(2, 3, 7.0);
        let results = net.check_internal_nodes(1e-9);
        for (node, ok) in &results {
            if *node == 0 || *node == 3 {
                // Source/sink nodes won't be balanced
            } else {
                assert!(ok, "Internal node {} should be balanced", node);
            }
        }
    }
}
