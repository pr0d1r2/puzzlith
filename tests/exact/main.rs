//! Mirror test for `exact/mod.rs`: its public API, reached from outside
//! the crate as every sibling and user reaches it (root V12).

mod rational;

use puzzle_notation::exact;

#[test]
fn node_names_its_directory() {
    assert_eq!(exact::NODE, "exact");
}

#[test]
fn seam_types_are_public() {
    let i = exact::Interval { lo: 1.0, hi: 2.0 };
    assert!(i.lo < i.hi);
    assert_ne!(exact::Side::Below, exact::Side::Straddles);
    assert_eq!(
        exact::ExactError::DivideByZero,
        exact::ExactError::DivideByZero
    );
    assert!(std::any::type_name::<exact::Rational>().ends_with("Rational"));
}
