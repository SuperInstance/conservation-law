# Changelog

## 0.2.0

Checks no longer pass when nothing was checked. These change behaviour.

- `merge` adds the other law's total. Before, it added `other.total - other.component_sum()`, so two balanced laws merged into a broken one.
- `check`, `check_meta_law` and `Violation::check_law` fail a law with no components or with NaN.
- `ScalingAnalysis::analyze` of an empty list is not conserved.
- `FluxNetwork::check_node` is false for a node with no flux.
- `detect_symmetry` reports nothing if a state is NaN or infinite. Before, all-NaN input was "time translation" symmetric.
- `energy_conserved` and `entropy_increases` are false for fewer than two states.
- `find_total_invariant` needs two observations and at least one quantity.
- `temperature_from_change` returns NaN for a NaN `dt`.
- `FluxNetwork` is exported at the crate root.
