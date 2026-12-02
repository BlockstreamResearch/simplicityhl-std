use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case};

fn arb_u16() -> impl Strategy<Value = u16> {
    any::<u16>()
}

fn arb_fitting() -> impl Strategy<Value = (u16, u16, u16)> {
    (arb_u16(), arb_u16(), arb_u16()).prop_filter(
        "non-zero divisor and a quotient that fits u16",
        |&(a, b, c)| Case::expected_mul_div(a, b, c).is_some(),
    )
}

fn arb_half_width() -> impl Strategy<Value = u16> {
    any::<u8>().prop_map(u16::from)
}

fn arb_non_zero_u16() -> impl Strategy<Value = u16> {
    1..=u16::MAX
}

fn arb_product_fits() -> impl Strategy<Value = (u16, u16, u16)> {
    (arb_half_width(), arb_half_width(), arb_non_zero_u16())
}

fn arb_intermediate_overflow() -> impl Strategy<Value = (u16, u16, u16)> {
    (2..=u16::MAX).prop_flat_map(|a| (Just(a), Just(u16::MAX), a..=u16::MAX))
}

/// `a * b / c > MAX`, with `c` biased towards the largest such divisor, where the
/// quotient exceeds `MAX` by the least.
fn arb_result_overflow() -> impl Strategy<Value = (u16, u16, u16)> {
    (arb_u16(), arb_u16())
        .prop_filter("the product exceeds u16", |&(a, b)| {
            u32::from(a) * u32::from(b) > u32::from(u16::MAX)
        })
        .prop_flat_map(|(a, b)| {
            let max_c = u16::try_from((u32::from(a) * u32::from(b)) >> u16::BITS)
                .expect("the product is below 2^32");

            (Just(a), Just(b), prop_oneof![Just(max_c), 1..=max_c])
        })
}

// 0. mul_div
#[simplex::fuzz]
fn mul_div_16_fitting(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fitting(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_16_product_is_u16(context: TestContext<FuzzMode>) {
    accepts(&context, arb_product_fits(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_16_intermediate_overflow(context: TestContext<FuzzMode>) {
    accepts(&context, arb_intermediate_overflow(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_16_rejects_result_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_result_overflow(), |(a, b, c)| {
        case::mul_div_overflows(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_16_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, (arb_u16(), arb_u16()), |(a, b)| {
        case::mul_div_by_zero(a, b)
    });
}
