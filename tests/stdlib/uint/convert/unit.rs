use crate::common::core::Expect::AssertFailed;
use crate::uint::num::UintFuzz;

use super::case::ConvertCase;

/// Every value up to `max_of(fits)` converts to itself.
pub fn preserves_value<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    for a in samples(T::ZERO, T::max_of(fits)) {
        C::new(a, a).accepts();
    }
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is what the
/// conversion returns without its guard, the low `fits` bits: only the guard can reject.
pub fn rejects_overflow<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    let max = T::max_of(fits);

    for a in samples(max + T::ONE, T::max_of(C::SOURCE_BITS)) {
        C::new(a, a & max).rejects(AssertFailed);
    }
}

/// Flips the lowest and the highest result bit, so a check missing on any end of the
/// result, such as one part of a split, is caught.
pub fn rejects_wrong_expected<C: ConvertCase<Uint = T>, T: UintFuzz>(fits: u32) {
    let mut flipped_bits = vec![0, fits - 1];
    flipped_bits.dedup();

    for a in samples(T::ZERO, T::max_of(fits)) {
        for &bit in &flipped_bits {
            C::new(a, a ^ (T::ONE << bit)).rejects(AssertFailed);
        }
    }
}

/// All of `low..=high` if it is small, otherwise both ends and their neighbours.
fn samples<T: UintFuzz>(low: T, high: T) -> Vec<T> {
    if high - low >= T::from(16) {
        return vec![low, low + T::ONE, high - T::ONE, high];
    }

    let mut values = vec![low];

    while let Some(&last) = values.last()
        && last < high
    {
        values.push(last + T::ONE);
    }

    values
}
