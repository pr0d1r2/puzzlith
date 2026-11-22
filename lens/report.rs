//! Reading a report back (D58: it parses like any other file) and its
//! canonical layout (lens T9).

use crate::syntax::ast::{Name, Refusal};

/// A report as text: its lens blocks line by line, then the closing lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportFile {
    /// `report <puzzle>`
    pub puzzle: Name,
    /// One block per lens, in file order.
    pub lenses: Vec<ReportLens>,
    /// What follows `conflicts`.
    pub conflicts: String,
    /// What follows `dominates`.
    pub dominates: String,
    /// The `exit` code.
    pub exit: u8,
    /// The lines under `values`, if any.
    pub values: Vec<String>,
}

/// One `lens <name>` block: its lines after the name, spaces collapsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportLens {
    /// `lens <name>`
    pub name: Name,
    /// `via ..` through `resolved` | `unresolved` | `impossible`.
    pub lines: Vec<String>,
}

/// Parses a report, refusing at the line and column that breaks its shape.
pub fn parse_report(_file: &str, _text: &str) -> Result<ReportFile, Refusal> {
    todo!("lens T9")
}

/// The canonical text of a report.
pub fn print_report_file(_r: &ReportFile) -> String {
    todo!("lens T9")
}

/// `parse_report` then `print_report_file`.
pub fn fmt_report(file: &str, text: &str) -> Result<String, Refusal> {
    parse_report(file, text).map(|r| print_report_file(&r))
}
