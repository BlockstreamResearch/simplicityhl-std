use crate::common::core::Expect::{self, AssertFailed};
use crate::uint::check::check_all;
use crate::uint::num::UintFuzz;

use super::case::ConvertCase;

/// The largest domain, in bits, that the tests check value by value and bit by bit.
pub const EXHAUSTIVE_BITS: u32 = 4;

/// Every value up to `max_of(fits)` converts to itself.
pub fn preserves_value<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    check_all(samples(T::ZERO, T::max_of(fits)).map(|a| (C::new(a, a), Expect::Ok)));
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is what the
/// conversion returns without its guard, the low `fits` bits: only the guard can reject.
pub fn rejects_overflow<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    let max = T::max_of(fits);
    let overflows = samples(max + T::ONE, T::max_of(C::SOURCE_BITS));

    check_all(overflows.map(|a| (C::new(a, a & max), AssertFailed)));
}

/// Flips result bits one at a time, all of them on a small domain, otherwise the lowest and
/// the highest, so a check missing on any end of the result, such as one part of a split, is
/// caught.
pub fn rejects_wrong_expected<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    let flipped_bits: Vec<u32> = if fits <= EXHAUSTIVE_BITS {
        (0..fits).collect()
    } else {
        vec![0, fits - 1]
    };

    check_all(samples(T::ZERO, T::max_of(fits)).flat_map(|a| {
        flipped_bits
            .iter()
            .map(move |&bit| (C::new(a, a ^ (T::ONE << bit)), AssertFailed))
    }));
}

/// All of `low..=high` if it spans at most `2^EXHAUSTIVE_BITS` values, otherwise both ends and
/// their neighbours.
fn samples<T: UintFuzz>(low: T, high: T) -> impl Iterator<Item = T> {
    let mut values = vec![low];

    if high - low > T::max_of(EXHAUSTIVE_BITS) {
        values.extend([low + T::ONE, high - T::ONE, high]);
    } else {
        while let Some(&last) = values.last()
            && last < high
        {
            values.push(last + T::ONE);
        }
    }

    values.into_iter()
}
