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
