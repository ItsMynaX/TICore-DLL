//! TICore-DLL: Windows token acquisition and process-launching library.
//!
//! The stable external interface is the C ABI in [`api`]. The Rust modules
//! remain available to Rust consumers through the `rlib` crate type.

pub mod api;
pub mod launch;
pub mod privilege;
pub mod process;
pub mod service;
pub mod token;
