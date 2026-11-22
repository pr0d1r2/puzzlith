//! Mirror test for `exact/dot.rs` (D32, exact V5).

use num_bigint::BigInt;
use puzzle_notation::exact::{ExactError, exact_dot};

#[test]
fn bit_vectors_count_their_intersection() {
    // Tanimoto's c for 0/1 fingerprints: shared on-bits.
    let a = [1, 0, 1, 1, 0, 1];
    let b = [1, 1, 1, 0, 0, 1];
    assert_eq!(exact_dot(&a, &b), Ok(BigInt::from(3)));
}

#[test]
fn order_does_not_matter() {
    let a = [3, -7, 11, 2];
    let b = [5, 4, -1, 9];
    let (mut ra, mut rb) = (a, b);
    ra.reverse();
    rb.reverse();
    assert_eq!(exact_dot(&a, &b), exact_dot(&ra, &rb));
}

#[test]
fn sums_past_i128_stay_exact() {
    let a = [i64::MAX; 4];
    let expected = BigInt::from(i64::MAX) * BigInt::from(i64::MAX) * BigInt::from(4);
    assert_eq!(exact_dot(&a, &a), Ok(expected));
    let n = [i64::MIN; 4];
    assert!(exact_dot(&n, &a).is_ok_and(|v| v < BigInt::from(0)));
}

#[test]
fn lengths_must_match() {
    assert_eq!(exact_dot(&[1, 2], &[1]), Err(ExactError::LengthMismatch));
}
