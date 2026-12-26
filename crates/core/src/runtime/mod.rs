//! Behaviour shared by every engine.

mod builtins;
pub mod ops;
mod value;

pub use builtins::{BUILTINS, Builtin, Rng};
pub use value::{List, Value};
