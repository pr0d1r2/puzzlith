//! Lines and tokens (T1): limits, ASCII, the version line, indentation,
//! names, numbers and symbols, each refusal naming file, line and column
//! (V3, V5, V6).

use super::ast::{Pos, Refusal};

/// The largest file read: 16 MiB (root V5).
pub const MAX_BYTES: usize = 16 * 1024 * 1024;

/// The deepest nesting a formula or type may have (root V5).
pub const MAX_DEPTH: usize = 64;

/// The one version this tool reads (root V4).
pub const VERSION_LINE: &str = "puzzle-notation 1";

/// What a token is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Tok {
    /// A name: a letter, then letters, digits, `_` and inner `-`.
    Name(String),
    /// A number literal, as written.
    Number(String),
    /// A symbol: `<=> => := -> != <= >= ( ) , : . = < > + - * /`.
    Sym(&'static str),
}

/// A token and where it starts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    /// What it is.
    pub tok: Tok,
    /// Where it starts.
    pub pos: Pos,
}

/// A non-blank line after the version line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Its 1-based line number.
    pub number: u32,
    /// Leading spaces: 0 for the header, 2 for body lines, 4 for nested ones.
    pub indent: usize,
    /// Its tokens.
    pub tokens: Vec<Token>,
}

/// Splits a file into lines of tokens, after checking its size, its
/// characters and its version line.
pub fn lines(file: &str, text: &str) -> Result<Vec<Line>, Refusal> {
    let _ = (file, text);
    todo!()
}

/// Tokens of one line's content, which starts at column `col`.
pub fn tokens(file: &str, number: u32, col: u32, content: &str) -> Result<Vec<Token>, Refusal> {
    let _ = (file, number, col, content);
    todo!()
}
