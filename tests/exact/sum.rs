//! Mirror test for `exact/sum.rs` (exact V4).

use proptest::prelude::*;
use puzzle_notation::exact::{ExactError, repro_sum};

fn sum(xs: &[f64]) -> f64 {
    repro_sum(xs).unwrap_or_else(|e| panic!("{xs:?}: {e:?}"))
}

#[test]
fn every_order_gives_the_correctly_rounded_sum() {
    // Naive left to right gives 0.6000000000000001; the exact sum of the
    // three doubles is nearer 0.6.
    let orders = [
        [0.1, 0.2, 0.3],
        [0.1, 0.3, 0.2],
        [0.2, 0.1, 0.3],
        [0.2, 0.3, 0.1],
        [0.3, 0.1, 0.2],
        [0.3, 0.2, 0.1],
    ];
    for o in orders {
        assert_eq!(sum(&o).to_bits(), 0.6_f64.to_bits(), "{o:?}");
    }
}

#[test]
fn cancellation_loses_nothing() {
    assert_eq!(sum(&[1e100, 1.0, -1e100]), 1.0);
    assert_eq!(sum(&[]), 0.0);
}

#[test]
fn ties_round_to_even() {
    let half_ulp = f64::from_bits(0x3CA0_0000_0000_0000); // 2^-53
    assert_eq!(sum(&[1.0, half_ulp]), 1.0);
    let one_up = f64::from_bits(1.0_f64.to_bits() + 1);
    assert_eq!(sum(&[one_up, half_ulp]).to_bits(), 1.0_f64.to_bits() + 2);
    // A tie just under 2 rounds up into the next binade.
    let below_two = f64::from_bits(2.0_f64.to_bits() - 1);
    assert_eq!(sum(&[below_two, half_ulp]), 2.0);
}

#[test]
fn subnormals_add_exactly() {
    let tiny = f64::from_bits(1);
    assert_eq!(sum(&[tiny, tiny, tiny]).to_bits(), 3);
    assert_eq!(
        sum(&[-tiny, -tiny]).to_bits(),
        (-f64::from_bits(2)).to_bits()
    );
}

#[test]
fn no_value_past_the_finite_floats() {
    assert_eq!(repro_sum(&[f64::MAX, f64::MAX]), Err(ExactError::NotFinite));
    assert_eq!(repro_sum(&[1.0, f64::NAN]), Err(ExactError::NotFinite));
    assert_eq!(repro_sum(&[f64::INFINITY]), Err(ExactError::NotFinite));
}

proptest! {
    #[test]
    fn reversing_and_rotating_change_nothing(xs in prop::collection::vec(-1e30_f64..1e30, 0..40), k in 0_usize..40) {
        let forward = repro_sum(&xs);
        let mut back = xs.clone();
        back.reverse();
        let mut rotated = xs.clone();
        if !rotated.is_empty() {
            let n = k % rotated.len();
            rotated.rotate_left(n);
        }
        prop_assert_eq!(forward.map(f64::to_bits), repro_sum(&back).map(f64::to_bits));
        prop_assert_eq!(forward.map(f64::to_bits), repro_sum(&rotated).map(f64::to_bits));
    }
}
