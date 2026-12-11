//! The generated Listener contract.
#![forbid(unsafe_code)]
// Configuration carries the whole Wording, so the enums that hold it are large.
#[allow(clippy::large_enum_variant)]
#[rustfmt::skip]
#[path = "generated.rs"]
mod generated;
pub use generated::*;

/// The declaration that generated this contract and describes it to clients.
pub const ETHOS: &str = include_str!("../ethos/meta.ethos");
