use conservation_law::flux::FluxNetwork;
use conservation_law::noether::detect_symmetry;
use conservation_law::scaling::{ScaleLevel, ScalingAnalysis};
use conservation_law::*;

#[test]
fn merging_two_balanced_laws_stays_balanced() {
    let mut a = ConservationLaw::code_law(1.0, 0.0, 1.0);
    a.merge(&ConservationLaw::code_law(2.0, 0.0, 2.0));
    assert_eq!(a.total, 3.0);
    assert!(a.check(1e-9));
}

#[test]
fn merging_keeps_the_other_laws_violation() {
    let mut a = ConservationLaw::code_law(1.0, 0.0, 1.0);
    a.merge(&ConservationLaw::code_law(2.0, 0.0, 5.0));
    assert!(!a.check(1e-9));
}

#[test]
fn nan_is_a_violation() {
    for law in [
        ConservationLaw::code_law(f64::NAN, 1.0, 1.0),
        ConservationLaw::code_law(1.0, 0.0, f64::NAN),
    ] {
        assert!(!law.check(1e-9));
        assert!(Violation::check_law(&law, 1e-9).is_some());
        assert!(Violation::check_law_with_cause(&law, 1e-9, ViolationCause::Unknown).is_some());
    }
}

#[test]
fn a_law_with_no_components_is_not_conserved() {
    let law = ConservationLaw::new("e", "q", vec![], 0.0);
    assert!(!law.check(1e-9));
    assert!(!law.check_meta_law(1e-9));
    assert!(Violation::check_law(&law, 1e-9).is_some());
}

#[test]
fn meta_law_does_not_pass_over_neutral_only_or_nan() {
    let neutral = ConservationLaw::new("n", "q", vec![Component::neutral("x", 1.0)], 0.0);
    assert!(!neutral.check_meta_law(1e-9));
    let mut law = ConservationLaw::code_law(1.0, 0.0, 1.0);
    law.components.push(Component::neutral("x", f64::NAN));
    assert!(!law.check_meta_law(1e-9));
}

#[test]
fn no_scales_is_not_conserved_at_all_scales() {
    assert!(!ScalingAnalysis::analyze(Vec::<(_, ScaleLevel)>::new(), 1e-9).conserved_at_all_scales);
}

#[test]
fn a_node_nothing_flows_through_is_not_shown_balanced() {
    let mut net = FluxNetwork::new("n", 3);
    net.add_flux(0, 1, 1.0);
    assert!(!net.check_node(2, 1e-9));
    assert!(!net.check_node(99, 1e-9));
}

#[test]
fn nan_states_have_no_symmetry() {
    assert!(detect_symmetry(&[f64::NAN; 4], 0.1).is_empty());
    assert!(detect_symmetry(&[1.0, f64::NAN, 1.0], 0.1).is_empty());
}

#[test]
fn short_histories_show_nothing() {
    let one = [ThermodynamicState::new(1.0, 1.0, 1.0, 1.0)];
    for h in [&one[..], &[]] {
        assert!(!ThermodynamicState::energy_conserved(h, 1e-9));
        assert!(!ThermodynamicState::entropy_increases(h));
    }
    let mut det = InvariantDetector::new(vec!["a".into()]);
    det.observe(vec![1.0]);
    assert!(det.find_total_invariant(1e-9).is_none());
    let mut det = InvariantDetector::new(vec![]);
    det.observe(vec![]);
    det.observe(vec![]);
    assert!(det.find_total_invariant(1e-9).is_none());
}

#[test]
fn a_nan_time_step_is_not_zero_temperature() {
    assert!(ThermodynamicState::temperature_from_change(1.0, 2.0, f64::NAN).is_nan());
}

#[test]
fn flux_network_is_at_the_root() {
    let _ = conservation_law::FluxNetwork::new("n", 0);
}
