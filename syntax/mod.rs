//! Parser, canonical printer and `fmt` for every notation file kind.

/// The spec node this module implements: its directory name.
pub const NODE: &str = "syntax";

pub mod ast;
pub mod lex;
pub mod parse;
pub mod print;

pub use parse::{parse_fill, parse_given, parse_lenses, parse_map, parse_puzzle};
pub use print::{fmt, print_fill, print_given, print_lenses, print_map, print_puzzle};
