use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, MulDivCase, MulDivUint};

fn arb_fitting<T: MulDivUint>() -> BoxedStrategy<(T, T, T)> {
    (T::arb_any(), T::arb_any(), T::arb_any())
        .prop_filter("non-zero divisor and a quotient that fits", |&(a, b, c)| {
            case::expected_mul_div(a, b, c).is_some()
        })
        .boxed()
}

/// `a * b <= MAX`, so the quotient fits for any non-zero divisor.
fn arb_product_fits<T: MulDivUint>() -> BoxedStrategy<(T, T, T)> {
    (T::arb_non_zero(), T::arb_non_zero())
        .prop_flat_map(|(a, c)| (Just(a), T::arb_fitting(T::ZERO, T::MAX / a), Just(c)))
        .boxed()
}

/// `a * b > MAX` while `a * b / c <= MAX`.
fn arb_intermediate_overflow<T: MulDivUint>() -> BoxedStrategy<(T, T, T)> {
    T::arb_fitting(T::ONE + T::ONE, T::MAX)
        .prop_flat_map(|a| (Just(a), Just(T::MAX), T::arb_fitting(a, T::MAX)))
        .boxed()
}

/// `a * b / c > MAX`, with `c` biased towards the largest such divisor, where the
/// quotient exceeds `MAX` by the least.
fn arb_result_overflow<T: MulDivUint>() -> BoxedStrategy<(T, T, T)> {
    (T::arb_any(), T::arb_any())
        .prop_filter("the product exceeds MAX", |&(a, b)| {
            a.mul_wide(b).0 > T::ZERO
        })
        .prop_flat_map(|(a, b)| {
            let max_c = a.mul_wide(b).0;

            (
                Just(a),
                Just(b),
                prop_oneof![Just(max_c), T::arb_fitting(T::ONE, max_c)],
            )
        })
        .boxed()
}

pub fn fitting<C: MulDivCase<Uint = T>, T: MulDivUint>(context: &TestContext<FuzzMode>) {
    accepts(context, arb_fitting::<T>(), |(a, b, c)| {
        case::fitting::<C, T>(a, b, c)
    });
}

pub fn product_fits<C: MulDivCase<Uint = T>, T: MulDivUint>(context: &TestContext<FuzzMode>) {
    accepts(context, arb_product_fits::<T>(), |(a, b, c)| {
        case::fitting::<C, T>(a, b, c)
    });
}

pub fn intermediate_overflow<C: MulDivCase<Uint = T>, T: MulDivUint>(
    context: &TestContext<FuzzMode>,
) {
    accepts(context, arb_intermediate_overflow::<T>(), |(a, b, c)| {
        case::fitting::<C, T>(a, b, c)
    });
}

pub fn rejects_result_overflow<C: MulDivCase<Uint = T>, T: MulDivUint>(
    context: &TestContext<FuzzMode>,
) {
    rejects(context, arb_result_overflow::<T>(), |(a, b, c)| {
        case::overflows::<C, T>(a, b, c)
    });
}

pub fn rejects_div_by_zero<C: MulDivCase<Uint = T>, T: MulDivUint>(
    context: &TestContext<FuzzMode>,
) {
    rejects(context, (T::arb_any(), T::arb_any()), |(a, b)| {
        case::by_zero::<C, T>(a, b)
    });
}
