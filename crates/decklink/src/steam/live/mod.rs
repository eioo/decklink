//! Live Steam integration through the local Chrome DevTools Protocol endpoint.
//!
//! Reads are always available. Writes require explicit confirmation, validate
//! inputs and the target shortcut, and verify the result by reading it back
//! from the running client.

pub mod artwork;
pub mod capabilities;
pub mod compatibility;
pub mod compatibility_write;
pub mod connection;
pub mod discovery;
pub mod errors;
pub mod js;
pub mod models;
pub mod process;
pub mod protocol;
pub mod service;
mod shortcut_scripts;
pub mod shortcut_write;
pub mod shortcuts;

#[cfg(test)]
mod test_support;
