//! # sim-core — grundy-sim's shared machinery
//!
//! **Status: milestone M1.** Moved in from `grundycraft/research/smallinv`:
//! deterministic randomness and beliefs. New: integer simulated time.
//!
//! - [`rng`]: SplitMix64, one seeded source of randomness (invariant 02).
//! - [`pmf`]: beliefs as hypotheses with probabilities; Bayesian update; sampling.
//! - [`time`]: simulated time as whole milliseconds (invariant 02; never the wall clock).
//!
//! Depends on no other grundy-sim crate yet. Decision 0006 lists `proto` as a
//! dependency for shared IDs; that arrives when IDs do.

pub mod pmf;
pub mod rng;
pub mod time;
