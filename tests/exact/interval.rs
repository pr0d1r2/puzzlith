//! Mirror test for `exact/interval.rs` (exact V2, V3).

use puzzle_notation::exact::{ExactError, Interval, Rational, Side};

fn iv(lo: f64, hi: f64) -> Interval {
    Interval::new(lo, hi).unwrap_or_else(|e| panic!("[{lo}, {hi}]: {e:?}"))
}

fn exact(x: f64) -> Rational {
    Rational::from_f64_exact(x).unwrap_or_else(|e| panic!("{x}: {e:?}"))
}

fn encloses(i: &Interval, value: &Rational) -> bool {
    exact(i.lo()) <= *value && *value <= exact(i.hi())
}

#[test]
fn new_refuses_disorder_and_non_finite() {
    assert_eq!(Interval::new(2.0, 1.0), Err(ExactError::NotFinite));
    assert_eq!(Interval::new(f64::NAN, 1.0), Err(ExactError::NotFinite));
    assert_eq!(
        Interval::new(0.0, f64::INFINITY),
        Err(ExactError::NotFinite)
    );
}

#[test]
fn floats_have_exact_rational_values() {
    assert_eq!(
        exact(0.5),
        Rational::parse("1/2").unwrap_or_else(|e| panic!("{e:?}"))
    );
    assert_eq!(exact(-3.0).to_string(), "-3");
    assert_eq!(exact(0.1).to_string(), "3602879701896397/36028797018963968");
    assert_eq!(
        Rational::from_f64_exact(f64::NAN),
        Err(ExactError::NotFinite)
    );
}

#[test]
fn sum_encloses_the_real_sum() {
    let s = iv(0.1, 0.1).add(&iv(0.2, 0.2));
    assert!(encloses(&s, &exact(0.1).add(&exact(0.2))));
    assert!(s.lo() < s.hi());
}

#[test]
fn difference_and_product_enclose_across_signs() {
    let d = iv(1.0, 2.0).sub(&iv(0.5, 3.0));
    assert!(encloses(&d, &exact(-2.0)) && encloses(&d, &exact(1.5)));
    let p = iv(-2.0, 3.0).mul(&iv(4.0, 5.0));
    assert!(encloses(&p, &exact(-10.0)) && encloses(&p, &exact(15.0)));
    let n = iv(-3.0, -2.0).mul(&iv(-5.0, -4.0));
    assert!(encloses(&n, &exact(8.0)) && encloses(&n, &exact(15.0)));
}

#[test]
fn only_a_whole_interval_decides() {
    let six = Rational::from_integer(6);
    assert_eq!(iv(4.0, 5.0).side_of(&six), Side::Below);
    assert_eq!(iv(7.0, 8.0).side_of(&six), Side::Above);
    assert_eq!(iv(5.0, 7.0).side_of(&six), Side::Straddles);
    assert_eq!(iv(5.0, 6.0).side_of(&six), Side::Straddles);
}

#[test]
fn rationals_are_enclosed_exactly() {
    for text in [
        "1/3",
        "-2/7",
        "0",
        "5",
        "1e-300",
        "-123456789123456789123456789/7",
        "1e308",
    ] {
        let q = Rational::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        let i = Interval::from_rational(&q).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        assert!(encloses(&i, &q), "{text}: {i:?}");
        assert!(
            i.hi() - i.lo() <= (i.hi().abs() + f64::MIN_POSITIVE) * 1e-14,
            "{text} too wide: {i:?}"
        );
    }
    let half = Rational::parse("1/2").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(Interval::from_rational(&half), Ok(iv(0.5, 0.5)));
    let huge = Rational::parse("1e309").unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(Interval::from_rational(&huge), Err(ExactError::NotFinite));
}
