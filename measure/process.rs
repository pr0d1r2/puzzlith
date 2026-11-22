//! Measures as allowlisted processes (D12, V1, V10): JSON in on stdin,
//! values out on stdout, the executable pinned by its SHA-256, run with a
//! cleared environment in a fresh working directory, under a timeout.

use super::{Context, Measure, Output, Registry};
use crate::eval::Value;

/// One allowlisted executable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessMeasure {
    /// The executable.
    pub path: String,
    /// Its SHA-256, lowercase hex; checked before every run.
    pub sha256: String,
    /// Seconds before it is killed and refused.
    pub timeout: u64,
}

/// SHA-256 of a file, lowercase hex.
pub fn sha256_hex(path: &str) -> Result<String, String> {
    let _ = path;
    todo!()
}

impl Measure for ProcessMeasure {
    fn eval_batch(&self, ctx: &Context<'_>, args: &[Value]) -> Result<Vec<Output>, String> {
        let _ = (ctx, args);
        todo!()
    }
}

impl Registry {
    /// Every `allow` line of an allowlist file, as a `ProcessMeasure`.
    pub fn from_allowlist(file: &str, text: &str) -> Result<Self, String> {
        let _ = (file, text);
        todo!()
    }
}
