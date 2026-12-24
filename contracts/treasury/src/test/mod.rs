//! Test suite for the treasury contract.
//!
//! One module per area of behaviour, mirroring
//! `contracts/keeper-registry/src/test/mod.rs`'s layout.

mod admin;
mod common;
mod conservation;
mod distribution;
mod events;
mod recipients;
mod reconfiguration;
mod reentrancy;
mod scaffold;
mod ttl;
mod views;
