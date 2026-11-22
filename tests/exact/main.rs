//! Mirror test for `exact/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

mod dot;
mod interval;
mod rational;
mod sum;

use puzzle_notation::exact;

#[test]
fn node_names_its_directory() {
    assert_eq!(exact::NODE, "exact");
}

#[test]
fn seam_types_are_public() {
    assert_ne!(exact::Side::Below, exact::Side::Straddles);
    assert_eq!(
        exact::ExactError::DivideByZero,
        exact::ExactError::DivideByZero
    );
    assert!(std::any::type_name::<exact::Rational>().ends_with("Rational"));
}

#[test]
fn exact_errors_read_as_plain_words() {
    use exact::ExactError::*;
    let said = |e: exact::ExactError| e.to_string();
    assert_eq!(said(DivideByZero), "division by zero");
    assert_eq!(
        said(Malformed),
        "not a number: write an integer, n/d, a decimal or 1e-9"
    );
    assert_eq!(
        said(NotFinite),
        "not finite: infinite, NaN, too large, or an interval whose ends are out of order"
    );
    assert_eq!(
        said(LengthMismatch),
        "the two vectors have different lengths"
    );
    for e in [DivideByZero, Malformed, NotFinite, LengthMismatch] {
        assert!(!said(e).contains(&format!("{e:?}")), "{e:?} leaks its name");
    }
}
