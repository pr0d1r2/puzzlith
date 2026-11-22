//! Intervals of reals, outward rounded (V2), and where one sits against an
//! exact bound (V3).

use super::{ExactError, Rational, Side};

/// `[lo, hi]`, finite, `lo <= hi`; every operation widens its result by
/// one ulp each way, so it encloses the true real result.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interval {
    lo: f64,
    hi: f64,
}

impl Interval {
    /// `[lo, hi]`; refused unless both are finite and `lo <= hi`.
    pub fn new(lo: f64, hi: f64) -> Result<Self, ExactError> {
        if lo.is_finite() && hi.is_finite() && lo <= hi {
            Ok(Self { lo, hi })
        } else {
            Err(ExactError::NotFinite)
        }
    }

    /// The float interval found to enclose `q`: the nearest float, widened
    /// one ulp at a time until exact comparison shows `lo <= q <= hi`. A
    /// value past the finite floats has no interval.
    pub fn from_rational(q: &Rational) -> Result<Self, ExactError> {
        let start = q.approx_f64();
        let exact = |x: f64| Rational::from_f64_exact(x);
        let (mut lo, mut hi) = (start, start);
        // `approx_f64` keeps 1000 bits of each part, so the start is a few
        // ulps from `q` and each loop ends after a few steps; past the
        // finite floats the start is infinite and `exact` refuses it.
        while exact(lo)? > *q {
            lo = lo.next_down();
        }
        while exact(hi)? < *q {
            hi = hi.next_up();
        }
        Self::new(lo, hi)
    }

    /// Lower end.
    pub fn lo(&self) -> f64 {
        self.lo
    }

    /// Upper end.
    pub fn hi(&self) -> f64 {
        self.hi
    }

    /// Encloses `self + other`.
    pub fn add(&self, other: &Self) -> Self {
        outward(self.lo + other.lo, self.hi + other.hi)
    }

    /// Encloses `self - other`.
    pub fn sub(&self, other: &Self) -> Self {
        outward(self.lo - other.hi, self.hi - other.lo)
    }

    /// Encloses `self * other`: the extremes of the four end products.
    pub fn mul(&self, other: &Self) -> Self {
        let p = [
            self.lo * other.lo,
            self.lo * other.hi,
            self.hi * other.lo,
            self.hi * other.hi,
        ];
        let lo = p.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = p.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        outward(lo, hi)
    }

    /// `Below` or `Above` only when the whole interval is strictly on that
    /// side of `bound`; touching or containing it is `Straddles` (V3). An
    /// end that overflowed to infinity never decides.
    pub fn side_of(&self, bound: &Rational) -> Side {
        let exact = |x: f64| Rational::from_f64_exact(x).ok();
        if exact(self.hi).is_some_and(|hi| hi < *bound) {
            Side::Below
        } else if exact(self.lo).is_some_and(|lo| lo > *bound) {
            Side::Above
        } else {
            Side::Straddles
        }
    }
}

/// `[lo, hi]` widened by one ulp each way, so rounding inside the
/// operation that produced the ends cannot leave the true result out.
fn outward(lo: f64, hi: f64) -> Interval {
    Interval {
        lo: lo.next_down(),
        hi: hi.next_up(),
    }
}
