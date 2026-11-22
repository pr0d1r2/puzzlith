//! The `puzzle` command: a thin layer over the modules (D22). Files in,
//! printed results out, exit codes from the root (root V8).

use std::io::Write;

/// The spec node this module implements: its directory name.
pub const NODE: &str = "cli";

/// Runs the command `args` (without the program name); returns its exit
/// code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let _ = (args, out, err);
    todo!()
}
