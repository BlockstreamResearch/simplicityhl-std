use simplex::fuzz::proptest::prelude::{Just, any};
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

fn arb_result_overflow() -> impl Strategy<Value = (u32, u32, u32)> {
    (2..=u32::MAX).prop_flat_map(|a| (Just(a), Just(u32::MAX), 1..a))
}

fn arb_zero_divisor() -> impl Strategy<Value = (u32, u32, u32)> {
    (arb_u32(), arb_u32(), Just(0))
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
        case::mul_div_fails(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_32_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_zero_divisor(), |(a, b, c)| {
        case::mul_div_fails(a, b, c)
    });
}
