//! Tutorial: conservation-law — γ + H = C framework

use conservation_law::{
    ConservationLaw, Component, ComponentKind,
    flux::{Flux, FluxNetwork},
};

fn main() {
    println!("=== Conservation Law Tutorial ===\n");

    // Part 1: Components
    println!("Part 1: Components");
    let gamma = Component::generative("testing_capacity", 70.0);
    let entropy = Component::entropic("uncertainty", 30.0);
    let neutral = Component::neutral("baseline", 10.0);
    println!("  γ (generative) = {:.1}", gamma.value);
    println!("  H (entropic)   = {:.1}", entropy.value);
    println!("  N (neutral)    = {:.1}", neutral.value);
    println!();

    // Part 2: Conservation law
    println!("Part 2: Conservation law γ + H = C");
    let law = ConservationLaw::new(
        "fleet_capacity",
        "total_capacity",
        vec![gamma, entropy, neutral],
        110.0,
    );
    println!("  Component sum: {:.1}", law.component_sum());
    println!("  Generative sum: {:.1}", law.generative_sum());
    println!("  Entropic sum: {:.1}", law.entropic_sum());
    println!("  Total C: {:.1}", law.total);
    println!();

    // Part 3: Flux network
    println!("Part 3: Flux network");
    let mut flux_net = FluxNetwork::new("fleet_capacity", 4);
    flux_net.add_flux(0, 1, 10.0);
    flux_net.add_flux(1, 2, 5.0);
    flux_net.add_flux(2, 3, 3.0);
    flux_net.add_flux(3, 0, 2.0);

    for node in 0..4 {
        println!("  Node {}: in={:.1} out={:.1} balanced={}",
            node, flux_net.flux_in(node), flux_net.flux_out(node),
            flux_net.check_node(node, 0.01));
    }
    println!("  Total flux: {:.1}", flux_net.total_flux());
    println!();

    // Part 4: Check conservation
    println!("Part 4: Internal node conservation");
    let checks = flux_net.check_internal_nodes(0.01);
    for (node, ok) in &checks {
        println!("  Node {}: conserved={}", node, ok);
    }
}
