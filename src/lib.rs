//! Owner-only Curriculum Meta Signal. This is not the CST1 or attachment wire.
#[path = "generated/signal.rs"]
mod signal;
pub use signal::*;

#[cfg(unix)]
pub mod exchange;
