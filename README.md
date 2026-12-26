# conservation-law

A generalized conservation law framework for information systems.

**The Meta-Law: γ + H = C**

In any closed system of verification, the generative capacity (γ) plus entropy/uncertainty (H) equals the total conserved capacity (C).

This is not physics envy — it's the observation that the same mathematical structure governing energy conservation in physics also governs:

- **Code**: testing capacity = features + uncertainty
- **Agents**: compute = useful work + waste
- **Fleets**: bandwidth = signal + noise

## The Theory

### The Meta-Law

The central insight is that **all verification systems obey conservation laws**. When you write code, you have a fixed "verification budget" — your testing capacity. This splits into:

- **γ (generative)**: The productive output — features that work, tests that pass, APIs that respond
- **H (entropic)**: The uncertainty — edge cases, race conditions, undefined behavior, tech debt

These sum to a constant C: the total capacity of your verification system.

Add a feature (γ goes up)? Something else gets less certain (H goes up). Remove tech debt (H goes down)? You free up capacity for more features (γ goes up). You can't escape the law — you can only move within it.

### Noether's Theorem for Code

In physics, Emmy Noether proved that every continuous symmetry corresponds to a conservation law:

| Symmetry | Conservation Law |
|----------|-----------------|
| Time translation | Energy |
| Spatial translation | Momentum |
| Rotation | Angular momentum |

The same principle applies to code. If your system's behavior is invariant under a transformation, there's a conserved quantity hiding in it. Time-translation invariance in tests → energy conservation in your test suite. Spatial invariance across modules → momentum conservation in your architecture.

### Kirchhoff's Laws for Information

Electrical circuits obey Kirchhoff's current law: what flows in must flow out. The same applies to information flow in a fleet. At any node (service, agent, function), the total information flowing in equals the total flowing out. Violations mean you have a leak — or an undocumented external input.

### Thermodynamics of Code

The four laws of thermodynamics map directly:

- **Zeroth**: Systems in equilibrium share the same "temperature" (rate of change)
- **First**: Energy (compute/resources) is conserved
- **Second**: Entropy (disorder/uncertainty) always increases in isolated systems
- **Third**: Absolute zero entropy is unreachable — there's always some uncertainty

### Renormalization

The same conservation law holds at every scale. A function conserves its budget. A module conserves the sum of its functions. A crate conserves the sum of its modules. A fleet conserves the sum of its crates. This is renormalization — the law doesn't change as you zoom out.

## Usage

```rust
use conservation_law::{Component, ComponentKind, ConservationLaw, Flux, FluxNetwork};
use conservation_law::noether::NoetherPair;
use conservation_law::violations::Violation;
use conservation_law::thermodynamics::ThermodynamicState;
use conservation_law::invariants::InvariantDetector;
use conservation_law::scaling::ScalingAnalysis;

// Create a code conservation law: testing_capacity = features + uncertainty
let law = ConservationLaw::code_law(60.0, 40.0, 100.0);
assert!(law.check(1e-9)); // γ + H = C ✓

// Detect when conservation is violated
let broken = ConservationLaw::code_law(60.0, 30.0, 100.0);
if let Some(v) = Violation::check_law(&broken, 1e-9) {
    println!("Violation in {}: expected {}, got {}", v.law, v.expected, v.actual);
}

// Noether's theorem: symmetry → conservation law
let energy = NoetherPair::time_energy(60.0, 40.0);
assert_eq!(energy.conservation_law.conserved, "energy");

// Thermodynamic evolution (entropy always increases)
let state = ThermodynamicState::new(100.0, 10.0, 300.0, 1.0);
let next = state.evolve(1.0);
assert!(next.entropy > state.entropy); // second law holds

// Invariant detection from observations
let mut det = InvariantDetector::new(vec!["kinetic".into(), "potential".into()]);
det.observe(vec![60.0, 40.0]);
det.observe(vec![50.0, 50.0]);
let total = det.find_total_invariant(1e-9).unwrap(); // kinetic + potential = 100
```

## What is checked

The crate adds up the numbers you give it and compares them with the total you give it. It does not measure your code, agents or fleet, and the theory above is a way of thinking, not something the crate proves.

A check that cannot be made does not pass:

- A law with no components, or with a NaN in the sum, is not conserved.
- A scaling analysis of no laws is not conserved.
- A node with no flux is not balanced.
- One observation shows no total invariant, and one state shows neither thermodynamic law.

Limits:

- `merge` and `renormalize` add up. Residuals of opposite sign cancel.
- `merge` does not compare the `conserved` names.
- `scale_law` with a factor of 0 erases a violation.
- `detect_phase_transition` returns an empty list for an empty input. That is not a pass.
- At a difference exactly equal to the tolerance, `check` is false but `Violation::check_law` reports nothing.

## Modules

| Module | Description |
|--------|-------------|
| `law` | Core conservation law: γ + H = C |
| `flux` | Flux networks with Kirchhoff's current law |
| `noether` | Noether's theorem: symmetry ↔ conservation |
| `violations` | Violation detection and classification |
| `scaling` | Conservation across scales (renormalization) |
| `thermodynamics` | Thermodynamic laws for information systems |
| `invariants` | Automatic invariant detection from time series |

## Core Types

```text
struct ConservationLaw { name, conserved, components: Vec<Component>, total: f64 }
struct Component { name, value: f64, kind: ComponentKind }
enum ComponentKind { Generative, Entropic, Neutral }
struct Flux { source, sink, rate, law_name }
struct NoetherPair { symmetry, conservation_law }
struct Violation { law, expected, actual, magnitude, cause }
struct ThermodynamicState { energy, entropy, temperature, pressure }
```

## Why This Matters

Every system that verifies things — compilers, test suites, monitoring, agents — operates within a conservation law. You can't have infinite features with zero uncertainty. You can't have perfect signal with zero noise. But understanding the law lets you **choose your tradeoffs deliberately** instead of discovering them accidentally.

The SuperInstance framework uses this to:
1. Predict when a system is approaching a phase transition
2. Detect external perturbations (violations of closure)
3. Find hidden invariants that make systems robust
4. Scale reasoning from individual functions to entire fleets

## License

MIT
