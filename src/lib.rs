//! # Conservation Law
//!
//! A generalized conservation law framework: **γ + H = C**
//!
//! In any closed system of verification, the generative capacity (γ) plus
//! entropy/uncertainty (H) equals the total conserved capacity (C).
//!
//! This applies to code (testing capacity = features + uncertainty),
//! agents (compute = useful work + waste), and fleets (bandwidth = signal + noise).

pub mod law;
pub mod flux;
pub mod noether;
pub mod violations;
pub mod scaling;
pub mod thermodynamics;
pub mod invariants;

pub use law::{ConservationLaw, Component, ComponentKind};
pub use flux::Flux;
pub use noether::{NoetherPair, Symmetry};
pub use violations::{Violation, ViolationCause};
pub use thermodynamics::ThermodynamicState;
pub use scaling::ScalingAnalysis;
pub use invariants::InvariantDetector;
