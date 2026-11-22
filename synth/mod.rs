//! Synthetic given data with planted answers (D45, D56): the answer is
//! drawn first, the data built around it, and both checked.

use crate::syntax::ast::{Fill, Given, Puzzle};

/// The spec node this module implements: its directory name.
pub const NODE: &str = "synth";

/// SplitMix64, as the spec writes it: one seed, one stream, everywhere.
#[derive(Debug, Clone)]
pub struct SplitMix64 {
    _seam: (),
}

impl SplitMix64 {
    /// A stream from `seed`.
    pub fn new(seed: u64) -> Self {
        let _ = seed;
        todo!()
    }

    /// The next word.
    pub fn next_u64(&mut self) -> u64 {
        todo!()
    }

    /// A word below `n` (`n` > 0).
    pub fn below(&mut self, n: u64) -> u64 {
        let _ = n;
        todo!()
    }
}

/// Given data and a planted fill for catalogue puzzle `p`.
pub fn synth(p: &Puzzle, size: u64, seed: u64) -> Result<(Given, Fill), String> {
    let _ = (p, size, seed);
    todo!()
}
