//! Mirror test for `exact/rational.rs` (exact V1, V5).

use num_bigint::BigInt;
use puzzle_notation::exact::{ExactError, Rational};

fn q(s: &str) -> Rational {
    Rational::parse(s).unwrap_or_else(|e| panic!("{s}: {e:?}"))
}

#[test]
fn normalises_so_equal_values_print_equal() {
    assert_eq!(q("2/4"), q("1/2"));
    assert_eq!(q("2/-4").to_string(), "-1/2");
    assert_eq!(q("-6/3").to_string(), "-2");
    assert_eq!(q("0/5").to_string(), "0");
}

#[test]
fn new_refuses_a_zero_denominator() {
    assert_eq!(
        Rational::new(BigInt::from(1), BigInt::from(0)),
        Err(ExactError::DivideByZero)
    );
}

#[test]
fn parse_refuses_what_is_not_a_number() {
    for bad in ["", "1/", "/2", "a", "1/2/3", "--1", "1/0"] {
        assert!(Rational::parse(bad).is_err(), "{bad:?} parsed");
    }
    assert_eq!(Rational::parse("1/0"), Err(ExactError::DivideByZero));
}

#[test]
fn arithmetic_is_exact() {
    assert_eq!(q("1/3").add(&q("1/6")), q("1/2"));
    assert_eq!(q("1/3").sub(&q("1/2")), q("-1/6"));
    assert_eq!(q("2/3").mul(&q("9/4")), q("3/2"));
    assert_eq!(q("1/2").checked_div(&q("1/4")), Ok(q("2")));
    assert_eq!(q("1").checked_div(&q("0")), Err(ExactError::DivideByZero));
}

#[test]
fn integers_and_order() {
    assert_eq!(Rational::from_integer(-7), q("-7"));
    assert!(q("1/3") < q("1/2"));
    assert!(q("-1/2") < q("-1/3"));
    let mut v = vec![q("3/2"), q("-1"), q("1/2")];
    v.sort();
    assert_eq!(v, vec![q("-1"), q("1/2"), q("3/2")]);
}

#[test]
fn no_overflow_past_i64() {
    let big = Rational::from_integer(i64::MAX).mul(&Rational::from_integer(i64::MAX));
    assert_eq!(big.to_string(), "85070591730234615847396907784232501249");
}

#[test]
fn finite_floats_convert_exactly() {
    assert_eq!(Rational::from_f64_exact(0.75), Ok(q("3/4")));
    assert_eq!(
        Rational::from_f64_exact(f64::INFINITY),
        Err(ExactError::NotFinite)
    );
}

#[test]
fn large_and_subnormal_floats_convert_exactly() {
    assert_eq!(Rational::from_f64_exact(1e16), Ok(q("10000000000000000")));
    let tiny = Rational::from_f64_exact(f64::from_bits(1)).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(tiny.to_string().starts_with("1/"));
    assert!(tiny > Rational::from_integer(0));
}

#[test]
fn decimal_and_scientific_literals_are_exact() {
    assert_eq!(q("1.25"), q("5/4"));
    assert_eq!(q("-0.001"), q("-1/1000"));
    assert_eq!(q("1e-9"), q("1/1000000000"));
    assert_eq!(q("2.5e3"), q("2500"));
    assert_eq!(q("0.1").to_string(), "1/10");
    assert_eq!(q("1e4096").to_string().len(), 4097);
    for bad in [
        "1.",
        ".5",
        "1e",
        "1e-",
        "1.2.3",
        "1e5e5",
        "1.5/2",
        "1e4097",
        "1e-999999999",
    ] {
        assert_eq!(Rational::parse(bad), Err(ExactError::Malformed), "{bad:?}");
    }
}
