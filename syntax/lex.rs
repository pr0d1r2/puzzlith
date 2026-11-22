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

/// Symbols, longest first so `<=>` is never read as `<=` then `>`.
const SYMBOLS: [&str; 19] = [
    "<=>", "=>", ":=", "->", "!=", "<=", ">=", "(", ")", ",", ":", ".", "=", "<", ">", "+", "-",
    "*", "/",
];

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

/// A refusal at `line`, `col` of `file`.
pub fn refuse(file: &str, line: u32, col: u32, reason: &str) -> Refusal {
    Refusal {
        file: file.to_owned(),
        pos: Pos { line, col },
        reason: reason.to_owned(),
    }
}

/// Splits a file into lines of tokens, after checking its size, its
/// characters and its version line.
pub fn lines(file: &str, text: &str) -> Result<Vec<Line>, Refusal> {
    if text.len() > MAX_BYTES {
        return Err(refuse(file, 1, 1, "file is over the 16 MiB limit"));
    }
    let mut raw = text.split('\n');
    if raw.next() != Some(VERSION_LINE) {
        return Err(refuse(
            file,
            1,
            1,
            "unknown version line; expected `puzzle-notation 1`",
        ));
    }
    let mut out = Vec::new();
    for (number, content) in (2_u32..).zip(raw) {
        if let Some(line) = line(file, number, content)? {
            out.push(line);
        }
    }
    Ok(out)
}

/// One line after the version line; `None` when it is blank.
fn line(file: &str, number: u32, content: &str) -> Result<Option<Line>, Refusal> {
    if let Some(i) = content.find('\r') {
        return Err(refuse(
            file,
            number,
            col(i),
            "a carriage return; use LF line ends",
        ));
    }
    let body = content.trim_start_matches(' ');
    if body.is_empty() {
        return Ok(None);
    }
    let indent = content.len() - body.len();
    if !indent.is_multiple_of(2) {
        return Err(refuse(
            file,
            number,
            col(indent),
            "indent by 0, 2 or 4 spaces",
        ));
    }
    let tokens = tokens(file, number, col(indent), body)?;
    Ok(Some(Line {
        number,
        indent,
        tokens,
    }))
}

/// Column of byte offset `i`, 1-based; lines are far shorter than u32.
fn col(i: usize) -> u32 {
    u32::try_from(i).map_or(u32::MAX, |c| c.saturating_add(1))
}

/// Tokens of one line's content, which starts at column `col`.
pub fn tokens(file: &str, number: u32, col: u32, content: &str) -> Result<Vec<Token>, Refusal> {
    let bytes = content.as_bytes();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let at = col.saturating_add(u32::try_from(i).unwrap_or(u32::MAX));
        let fail = |reason: &str| refuse(file, number, at, reason);
        if !b.is_ascii() {
            return Err(fail("a non-ASCII character"));
        }
        let (tok, len) = match b {
            b' ' => {
                i += 1;
                continue;
            }
            b'\t' => return Err(fail("a tab; use spaces")),
            b'#' => return Err(fail("comments are not part of the notation")),
            b'a'..=b'z' | b'A'..=b'Z' => {
                let len = name_len(bytes, i);
                (Tok::Name(slice(content, i, len)), len)
            }
            b'0'..=b'9' => {
                let len = number_len(bytes, i);
                (Tok::Number(slice(content, i, len)), len)
            }
            b'-' if is_negative_literal(bytes, i) => {
                let len = 1 + number_len(bytes, i + 1);
                (Tok::Number(slice(content, i, len)), len)
            }
            b'-' if bytes.get(i + 1) != Some(&b'>') && !spaced(bytes, i) => {
                return Err(fail("binary minus must be spaced: `a - b`"));
            }
            _ => match SYMBOLS
                .iter()
                .find(|s| content.get(i..).is_some_and(|r| r.starts_with(*s)))
            {
                Some(s) => (Tok::Sym(s), s.len()),
                None => return Err(fail("a character the notation does not use")),
            },
        };
        out.push(Token {
            tok,
            pos: Pos {
                line: number,
                col: at,
            },
        });
        i += len;
    }
    Ok(out)
}

/// `len` bytes of `content` from `i`, as an owned string.
fn slice(content: &str, i: usize, len: usize) -> String {
    content.get(i..i + len).unwrap_or_default().to_owned()
}

/// Length of the name at `i`: letters, digits, `_`, and `-` with a letter
/// or digit after it.
fn name_len(bytes: &[u8], i: usize) -> usize {
    let mut j = i + 1;
    loop {
        match bytes.get(j) {
            Some(c) if c.is_ascii_alphanumeric() || *c == b'_' => j += 1,
            Some(b'-') if bytes.get(j + 1).is_some_and(u8::is_ascii_alphanumeric) => j += 1,
            _ => return j - i,
        }
    }
}

/// Length of the number at `i`: digits, then `/digits` or `.digits`, then
/// `e[-]digits`.
fn number_len(bytes: &[u8], i: usize) -> usize {
    let digits = |from: usize| {
        bytes
            .get(from..)
            .map_or(0, |r| r.iter().take_while(|c| c.is_ascii_digit()).count())
    };
    let mut j = i + digits(i);
    if matches!(bytes.get(j), Some(b'/' | b'.')) && digits(j + 1) > 0 {
        j += 1 + digits(j + 1);
    }
    if bytes.get(j) == Some(&b'e') {
        let sign = usize::from(bytes.get(j + 1) == Some(&b'-'));
        if digits(j + 1 + sign) > 0 {
            j += 1 + sign + digits(j + 1 + sign);
        }
    }
    j - i
}

/// A `-` that starts a negative literal: a digit follows, and it starts a
/// term (line start, or after a space, `(` or `,`), so `a -1` reads as two
/// terms and `a-1` is refused.
fn is_negative_literal(bytes: &[u8], i: usize) -> bool {
    let digit_next = bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
    let starts_term = i == 0 || matches!(bytes.get(i - 1), Some(b' ' | b'(' | b','));
    digit_next && starts_term
}

/// A binary `-` with a space on each side.
fn spaced(bytes: &[u8], i: usize) -> bool {
    i > 0 && bytes.get(i - 1) == Some(&b' ') && bytes.get(i + 1) == Some(&b' ')
}
