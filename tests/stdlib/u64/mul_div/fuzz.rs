use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case};

fn arb_u64() -> impl Strategy<Value = u64> {
    any::<u64>()
}

fn arb_fitting() -> impl Strategy<Value = (u64, u64, u64)> {
    (arb_u64(), arb_u64(), arb_u64()).prop_filter(
        "non-zero divisor and a quotient that fits u64",
        |&(a, b, c)| Case::expected_mul_div(a, b, c).is_some(),
    )
}

fn arb_half_width() -> impl Strategy<Value = u64> {
    any::<u32>().prop_map(u64::from)
}

fn arb_non_zero_u64() -> impl Strategy<Value = u64> {
    1..=u64::MAX
}

fn arb_product_fits() -> impl Strategy<Value = (u64, u64, u64)> {
    (arb_half_width(), arb_half_width(), arb_non_zero_u64())
}

fn arb_intermediate_overflow() -> impl Strategy<Value = (u64, u64, u64)> {
    (2..=u64::MAX).prop_flat_map(|a| (Just(a), Just(u64::MAX), a..=u64::MAX))
}

/// `a * b / c > MAX`, with `c` biased towards the largest such divisor, where the
/// quotient exceeds `MAX` by the least.
fn arb_result_overflow() -> impl Strategy<Value = (u64, u64, u64)> {
    (arb_u64(), arb_u64())
        .prop_filter("the product exceeds u64", |&(a, b)| {
            u128::from(a) * u128::from(b) > u128::from(u64::MAX)
        })
        .prop_flat_map(|(a, b)| {
            let max_c = u64::try_from((u128::from(a) * u128::from(b)) >> u64::BITS)
                .expect("the product is below 2^128");

            (Just(a), Just(b), prop_oneof![Just(max_c), 1..=max_c])
        })
}

// 0. mul_div
#[simplex::fuzz]
fn mul_div_64_fitting(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fitting(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_64_product_is_u64(context: TestContext<FuzzMode>) {
    accepts(&context, arb_product_fits(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_64_intermediate_overflow(context: TestContext<FuzzMode>) {
    accepts(&context, arb_intermediate_overflow(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_64_rejects_result_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_result_overflow(), |(a, b, c)| {
        case::mul_div_overflows(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_64_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, (arb_u64(), arb_u64()), |(a, b)| {
        case::mul_div_by_zero(a, b)
    });
}
