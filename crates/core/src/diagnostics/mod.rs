//! Errors shown to the programmer.

mod error;
pub mod suggest;

pub use error::{Error, ErrorCode};

pub type Result<T> = std::result::Result<T, Error>;
