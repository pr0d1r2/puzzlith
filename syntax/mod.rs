//! Parser, canonical printer and `fmt` for every notation file kind.

/// The spec node this module implements: its directory name.
pub const NODE: &str = "syntax";

pub mod ast;
pub mod check;
mod cursor;
pub mod data;
mod formula;
pub mod lex;
pub mod parse;
pub mod print;

pub use check::check_puzzle;
pub use data::{check_fill, check_given};
pub use parse::{parse_fill, parse_given, parse_lenses, parse_map, parse_none, parse_puzzle};
pub use print::{
    fmt, print_fill, print_formula, print_given, print_lenses, print_map, print_none, print_puzzle,
};
