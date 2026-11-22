//! Every parser and `fmt` on arbitrary bytes: they refuse, never panic
//! (root V5, V14), and whatever `fmt` accepts it prints canonically, so a
//! second `fmt` changes nothing (root V3).
#![no_main]

use libfuzzer_sys::fuzz_target;
use puzzle_notation::{lens, syntax};

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = syntax::parse_puzzle("f", text);
    let _ = syntax::parse_given("f", text);
    let _ = syntax::parse_map("f", text);
    let _ = syntax::parse_lenses("f", text);
    let _ = syntax::parse_fill("f", text);
    let _ = syntax::parse_none("f", text);
    if let Ok(once) = syntax::fmt("f", text) {
        assert_eq!(syntax::fmt("f", &once), Ok(once.clone()));
    }
    if let Ok(once) = lens::fmt_report("f", text) {
        assert_eq!(lens::fmt_report("f", &once), Ok(once.clone()));
    }
});
