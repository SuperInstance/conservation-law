# conservation-law

A generalized conservation law framework for information systems.

**The Meta-Law: γ + H = C**

In any closed system of verification, the generative capacity (γ) plus entropy/uncertainty (H) equals the total conserved capacity (C). This crate provides the mathematical primitives to model, verify, and scale conservation laws across codebases, agent fleets, and distributed systems.

[![Crates.io](https://img.shields.io/crates/v/conservation-law.svg)](https://crates.io/crates/conservation-law)
[![docs.rs](https://docs.rs/conservation-law/badge.svg)](https://docs.rs/conservation-law)

---

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                        lib.rs                               │
│  Re-exports: ConservationLaw, Flux, NoetherPair, Violation, │
│              ThermodynamicState, ScalingAnalysis,           │
│              InvariantDetector                                │
└─────────────────────────────────────────────────────────────┘
     │           │           │           │           │           │
     ▼           ▼           ▼           ▼           ▼           ▼
┌────────┐  ┌────────┐  ┌────────┐  ┌──────────┐  ┌────────┐  ┌──────────┐
│  law   │  │  flux  │  │ noether│  │violations│  │ scaling│  │invariants│
│ Core   │  │Network │  │Symmetry│  │Detection │  │Renorm. │  │Detection │
│ γ+H=C  │  │Kirchhoff│  │↔ Laws │  │Causes    │  │Analysis│  │Time Ser.│
└────────┘  └────────┘  └────────┘  └──────────┘  └────────┘  └──────────┘
     │                                            │
     ▼                                            ▼
┌──────────┐                              ┌──────────────┐
│thermodynamics│                          │   serde      │
│ 4 Laws   │                              │Serialize/De  │
│Zeroth-Third│                              └──────────────┘
└──────────┘
```

The crate is organized into seven orthogonal modules, each addressing a different facet of conservation reasoning. All public types derive `Serialize`/`Deserialize` for persistence and IPC. Zero external dependencies beyond `serde`.

### Design Philosophy

- **Compositional** — Build complex laws from simple `Component` primitives.
- **Verifiable** — Every law can be `check()`ed against a tolerance. Violations are classified by cause.
- **Scalable** — `ScalingAnalysis` proves the same law holds from function-level to fleet-level.
- **Thermodynamic** — Map information systems to entropy, temperature, and pressure for intuitive reasoning.

---

## Quick Start

```rust
use conservation_law::{ConservationLaw, Component, ComponentKind, Flux, FluxNetwork};
use conservation_law::noether::NoetherPair;
use conservation_law::violations::Violation;
use conservation_law::thermodynamics::ThermodynamicState;
use conservation_law::invariants::InvariantDetector;
use conservation_law::scaling::ScalingAnalysis;

// 1. Create a code conservation law: testing_capacity = features + uncertainty
let law = ConservationLaw::code_law(60.0, 40.0, 100.0);
assert!(law.check(1e-9)); // γ + H = C ✓

// 2. Detect when conservation is violated
let broken = ConservationLaw::code_law(60.0, 30.0, 100.0);
if let Some(v) = Violation::check_law(&broken, 1e-9) {
    println!("Violation: expected {}, got {} (cause: {:?})",
             v.expected, v.actual, v.cause);
}

// 3. Noether's theorem: symmetry → conservation law
let energy = NoetherPair::time_energy(60.0, 40.0);
assert_eq!(energy.symmetry.conserved_quantity(), "energy");
assert!(energy.conservation_law.check(1e-9));

// 4. Thermodynamic evolution (entropy always increases)
let state = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
let next = state.evolve(1.0);
assert!(next.entropy > state.entropy); // second law holds

// 5. Invariant detection from observations
let mut det = InvariantDetector::new(vec!["kinetic".into(), "potential".into()]);
det.observe(vec![60.0, 40.0]);
det.observe(vec![50.0, 50.0]);
let total = det.find_total_invariant(1e-9).unwrap(); // kinetic + potential = 100

// 6. Flux network: Kirchhoff's current law for information
let mut net = FluxNetwork::new("info_flow", 3);
net.add_flux(0, 1, 5.0);
net.add_flux(1, 2, 5.0);
assert!(net.check_node(1, 1e-9)); // in = out at node 1

// 7. Scaling: verify conservation across function → module → crate → fleet
let func_law = ConservationLaw::code_law(30.0, 20.0, 50.0);
let module_law = ConservationLaw::code_law(60.0, 40.0, 100.0);
let analysis = ScalingAnalysis::analyze(
    vec![(func_law, ScaleLevel::Function), (module_law, ScaleLevel::Module)],
    1e-9,
);
assert!(analysis.conserved_at_all_scales);
```

---

## API Reference

### Core Types

| Type | Fields | Description |
|------|--------|-------------|
| `ConservationLaw` | `name, conserved, components, total` | A named conservation law |
| `Component` | `name, value, kind` | A single term in a law |
| `ComponentKind` | `Generative / Entropic / Neutral` | Classification of component |
| `Flux` | `source, sink, rate, law_name` | Directed flow of conserved quantity |
| `FluxNetwork` | `law_name, fluxes, num_nodes` | Collection of fluxes with KCL checks |
| `NoetherPair` | `symmetry, conservation_law` | Symmetry ↔ conservation mapping |
| `Symmetry` | `TimeTranslation / SpatialTranslation / Rotation / Scale / Phase / Gauge / Custom` | Continuous symmetry types |
| `Violation` | `law, expected, actual, magnitude, cause` | Detected law violation |
| `ViolationCause` | `ExternalInput / MeasurementError / PhaseTransition / Unknown` | Why the law broke |
| `ThermodynamicState` | `energy, entropy, temperature, pressure` | State of an information system |
| `ScaleLevel` | `Function / Module / Crate / Fleet / Custom` | Hierarchy level |
| `ScalingAnalysis` | `scaled_laws, conserved_at_all_scales` | Multi-scale validation |
| `InvariantDetector` | `labels, history` | Time-series invariant finder |
| `InvariantResult` | `description, mean, std_dev, expression` | Detected invariant |

### Key Functions

| Function | Module | Description |
|----------|--------|-------------|
| `ConservationLaw::new` | `law` | Create a custom law |
| `ConservationLaw::code_law` | `law` | Preset: `testing_capacity = features + uncertainty` |
| `ConservationLaw::fleet_law` | `law` | Preset: `bandwidth = signal + noise` |
| `ConservationLaw::agent_law` | `law` | Preset: `compute = useful_work + waste` |
| `ConservationLaw::check` | `law` | Verify components sum to total within tolerance |
| `ConservationLaw::check_meta_law` | `law` | Verify γ + H = C |
| `ConservationLaw::residual` | `law` | Compute deviation from conservation |
| `ConservationLaw::merge` | `law` | Merge two laws into one |
| `FluxNetwork::add_flux` | `flux` | Add a directed flux |
| `FluxNetwork::check_node` | `flux` | Kirchhoff check at a node |
| `FluxNetwork::from_law` | `flux` | Build flux network from a conservation law |
| `NoetherPair::time_energy` | `noether` | Time translation → energy conservation |
| `NoetherPair::space_momentum` | `noether` | Spatial translation → momentum conservation |
| `detect_symmetry` | `noether` | Detect symmetries in state sequences |
| `Violation::check_law` | `violations` | Check a law and classify any violation |
| `Violation::detect_phase_transition` | `violations` | Detect temporary violations in time series |
| `ThermodynamicState::entropy_increases` | `thermodynamics` | Check second law on a history |
| `ThermodynamicState::evolve` | `thermodynamics` | Simulate one timestep (entropy increases) |
| `ScalingAnalysis::analyze` | `scaling` | Validate conservation across scale levels |
| `ScalingAnalysis::renormalize` | `scaling` | Aggregate lower-scale laws into higher-scale |
| `InvariantDetector::find_all` | `invariants` | Find single, pair, and total invariants |
| `InvariantDetector::to_conservation_law` | `invariants` | Convert a total invariant into a law |

---

## Integration Notes

### With Monitoring Dashboards

All types implement `Serialize`/`Deserialize`. Stream `Violation` structs to your monitoring stack:

```rust
let law = ConservationLaw::fleet_law(signal, noise, bandwidth);
if let Some(v) = Violation::check_law(&law, 0.01) {
    let json = serde_json::to_string(&v)?;
    // Send to Prometheus / Datadog / Grafana
}
```

### With CI/CD Pipelines

Use `code_law` to model test coverage vs. feature count:

```rust
let features = count_features();
let uncertainty = count_uncovered_lines();
let total_capacity = features + uncertainty; // or fixed budget
let law = ConservationLaw::code_law(features, uncertainty, total_capacity);
assert!(law.check(0.05), "Conservation violated: {} test capacity missing", law.residual());
```

### With Agent Fleets

Track compute allocation with `agent_law`:

```rust
let useful = measure_useful_work(&agent);
let waste = measure_overhead(&agent);
let total = useful + waste;
let law = ConservationLaw::agent_law(useful, waste, total);

// If violated, an external process is consuming resources
if let Some(v) = Violation::check_law(&law, 1e-3) {
    alert_ops(&agent, &v); // e.g., a memory leak or sidecar injection
}
```

### With Topological Data Analysis

Feed `InvariantDetector` with time-series metrics to discover hidden conservation laws:

```rust
let mut det = InvariantDetector::new(vec!["cpu".into(), "mem".into(), "io".into()]);
for snapshot in metrics_stream {
    det.observe(vec![snapshot.cpu, snapshot.mem, snapshot.io]);
}
for inv in det.find_all(0.01) {
    println!("Discovered invariant: {}", inv.description);
}
```

### With Renormalization Workflows

Aggregate component-level laws into fleet-level views:

```rust
let func_laws: Vec<ConservationLaw> = functions.iter().map(|f| f.conservation_law()).collect();
let module_law = ScalingAnalysis::renormalize(&func_laws, "Module Budget", "testing_capacity");
let crate_law = ScalingAnalysis::renormalize(&module_laws, "Crate Budget", "testing_capacity");
```

---

## Module Map

| Module | Description | Key Types |
|--------|-------------|-----------|
| `law` | Core conservation law: γ + H = C | `ConservationLaw`, `Component`, `ComponentKind` |
| `flux` | Flux networks with Kirchhoff's current law | `Flux`, `FluxNetwork` |
| `noether` | Noether's theorem: symmetry ↔ conservation | `NoetherPair`, `Symmetry` |
| `violations` | Violation detection and classification | `Violation`, `ViolationCause` |
| `scaling` | Conservation across scales (renormalization) | `ScaleLevel`, `ScaledLaw`, `ScalingAnalysis` |
| `thermodynamics` | Thermodynamic laws for information systems | `ThermodynamicState` |
| `invariants` | Automatic invariant detection from time series | `InvariantDetector`, `InvariantResult` |

---

## Testing

```bash
cargo test   # ~40 unit tests across all modules
cargo test law::tests::test_conservation_check_passes
cargo test flux::tests::test_kirchhoff_balanced
cargo test noether::tests::test_time_translation_gives_energy
cargo test violations::tests::test_phase_transition_detection
cargo test scaling::tests::test_renormalization
cargo test thermodynamics::tests::test_second_law_entropy_increases
cargo test invariants::tests::test_detect_constant_quantity
```

---

## License

MIT
