use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::uint::check::{EXHAUSTIVE_BITS, check_all, samples};
use crate::uint::num::UintFuzz;

use super::case::ConvertCase;

/// Every value up to `max_of(fits)` converts to itself.
pub fn preserves_value<C: ConvertCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    fits: u32,
) {
    check_all(
        ctx,
        samples(T::ZERO, T::max_of(fits)).map(|a| (C::new(a, a), Outcome::Accepted)),
    );
}

/// An overflow and a wrong `expected` both fail as `Rejection::Assertion`, so `expected` is what the
/// conversion returns without its guard, the low `fits` bits: only the guard can reject.
pub fn rejects_overflow<C: ConvertCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    fits: u32,
) {
    let max = T::max_of(fits);
    let overflows = samples(max + T::ONE, T::max_of(C::SOURCE_BITS));

    check_all(
        ctx,
        overflows.map(|a| (C::new(a, a & max), Outcome::Rejected(Rejection::Assertion))),
    );
}

/// Flips result bits one at a time, all of them on a small domain, otherwise the lowest and
/// the highest, so a check missing on any end of the result, such as one part of a split, is
/// caught.
pub fn rejects_wrong_expected<C: ConvertCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    fits: u32,
) {
    let flipped_bits: Vec<u32> = if fits <= EXHAUSTIVE_BITS {
        (0..fits).collect()
    } else {
        vec![0, fits - 1]
    };

    check_all(
        ctx,
        samples(T::ZERO, T::max_of(fits)).flat_map(|a| {
            flipped_bits.iter().map(move |&bit| {
                (
                    C::new(a, a ^ (T::ONE << bit)),
                    Outcome::Rejected(Rejection::Assertion),
                )
            })
        }),
    );
}
