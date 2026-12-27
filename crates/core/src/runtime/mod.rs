//! Behaviour shared by every engine.

mod builtins;
pub mod number;
pub mod ops;
pub mod sequence;
mod text;
mod value;

pub use builtins::{BUILTINS, Builtin, Rng};
pub use text::Text;
pub use value::{List, Value};
