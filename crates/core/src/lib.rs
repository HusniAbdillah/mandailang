//! The MandaiLang language core. It has no external dependencies.
//!
//! Layers, from the bottom up; each one only depends on those above it here:
//!
//! - [`diagnostics`]: bilingual errors and typo suggestions
//! - [`runtime`]: values, operator semantics, and built-in functions
//! - [`syntax`]: lexer, syntax tree, and parser
//! - [`engine`]: the bytecode compiler and virtual machine, plus a reference
//!   tree-walking interpreter used to cross-check them
//! - [`export`]: programs as C++ source code
//! - [`tooling`]: formatter and Batak script transliteration
//! - [`content`]: the glossary and cultural material

pub mod content;
pub mod diagnostics;
pub mod engine;
pub mod export;
pub mod runtime;
pub mod syntax;
pub mod tooling;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Deepest allowed nesting of function calls.
pub const MAX_CALL_DEPTH: usize = 100_000;
/// Largest text (in bytes) or list (in items), so that a runaway program
/// fails with an error instead of exhausting memory.
pub const MAX_SIZE: usize = 10_000_000;
