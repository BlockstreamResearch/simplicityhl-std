use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case};

fn arb_u32() -> impl Strategy<Value = u32> {
    any::<u32>()
}

fn arb_fitting() -> impl Strategy<Value = (u32, u32, u32)> {
    (arb_u32(), arb_u32(), arb_u32()).prop_filter(
        "non-zero divisor and a quotient that fits u32",
        |&(a, b, c)| Case::expected_mul_div(a, b, c).is_some(),
    )
}

fn arb_half_width() -> impl Strategy<Value = u32> {
    any::<u16>().prop_map(u32::from)
}

fn arb_non_zero_u32() -> impl Strategy<Value = u32> {
    1..=u32::MAX
}

fn arb_product_fits() -> impl Strategy<Value = (u32, u32, u32)> {
    (arb_half_width(), arb_half_width(), arb_non_zero_u32())
}

fn arb_intermediate_overflow() -> impl Strategy<Value = (u32, u32, u32)> {
    (2..=u32::MAX).prop_flat_map(|a| (Just(a), Just(u32::MAX), a..=u32::MAX))
}

/// `a * b / c > MAX`, with `c` biased towards the largest such divisor, where the
/// quotient exceeds `MAX` by the least.
fn arb_result_overflow() -> impl Strategy<Value = (u32, u32, u32)> {
    (arb_u32(), arb_u32())
        .prop_filter("the product exceeds u32", |&(a, b)| {
            u64::from(a) * u64::from(b) > u64::from(u32::MAX)
        })
        .prop_flat_map(|(a, b)| {
            let max_c = u32::try_from((u64::from(a) * u64::from(b)) >> u32::BITS)
                .expect("the product is below 2^64");

            (Just(a), Just(b), prop_oneof![Just(max_c), 1..=max_c])
        })
}

// 0. mul_div
#[simplex::fuzz]
fn mul_div_32_fitting(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fitting(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_32_product_is_u32(context: TestContext<FuzzMode>) {
    accepts(&context, arb_product_fits(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_32_intermediate_overflow(context: TestContext<FuzzMode>) {
    accepts(&context, arb_intermediate_overflow(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_32_rejects_result_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_result_overflow(), |(a, b, c)| {
        case::mul_div_overflows(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_32_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, (arb_u32(), arb_u32()), |(a, b)| {
        case::mul_div_by_zero(a, b)
    });
}
