//! # Conservation Law
//!
//! A generalized conservation law framework: **γ + H = C**
//!
//! In any closed system of verification, the generative capacity (γ) plus
//! entropy/uncertainty (H) equals the total conserved capacity (C).
//!
//! This applies to code (testing capacity = features + uncertainty),
//! agents (compute = useful work + waste), and fleets (bandwidth = signal + noise).

pub mod flux;
pub mod invariants;
pub mod law;
pub mod noether;
pub mod scaling;
pub mod thermodynamics;
pub mod violations;

pub use flux::{Flux, FluxNetwork};
pub use invariants::InvariantDetector;
pub use law::{Component, ComponentKind, ConservationLaw};
pub use noether::{NoetherPair, Symmetry};
pub use scaling::ScalingAnalysis;
pub use thermodynamics::ThermodynamicState;
pub use violations::{Violation, ViolationCause};
