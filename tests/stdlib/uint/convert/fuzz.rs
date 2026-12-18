use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::num::UintFuzz;

use super::case::ConvertCase;

pub fn preserves_value<C: ConvertCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    fits: u32,
) {
    accepts(context, arb_with_ends(T::ZERO, T::max_of(fits)), |a| {
        C::new(a, a)
    });
}

/// `expected` is the result without the guard, see `unit::rejects_overflow`.
pub fn rejects_overflow<C: ConvertCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    fits: u32,
) {
    let max = T::max_of(fits);
    let inputs = arb_with_ends(max + T::ONE, T::max_of(C::SOURCE_BITS));

    rejects(context, inputs, move |a| C::new(a, a & max));
}

/// `expected` differs from the result in one random bit.
pub fn rejects_wrong_expected<C: ConvertCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    fits: u32,
) {
    let inputs = (T::arb_range(T::ZERO, T::max_of(fits)), 0..fits);

    rejects(context, inputs, |(a, bit)| C::new(a, a ^ (T::ONE << bit)));
}

/// A value in `low..=high`, often exactly one of the ends, which a uniform draw almost
/// never hits on wide types.
fn arb_with_ends<T: UintFuzz>(low: T, high: T) -> BoxedStrategy<T> {
    prop_oneof![Just(low), Just(high), T::arb_range(low, high)].boxed()
}
