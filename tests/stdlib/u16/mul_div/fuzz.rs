use simplex::fuzz::proptest::prelude::{Just, any};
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

fn arb_result_overflow() -> impl Strategy<Value = (u16, u16, u16)> {
    (2..=u16::MAX).prop_flat_map(|a| (Just(a), Just(u16::MAX), 1..a))
}

fn arb_zero_divisor() -> impl Strategy<Value = (u16, u16, u16)> {
    (arb_u16(), arb_u16(), Just(0))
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
        case::mul_div_fails(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_16_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_zero_divisor(), |(a, b, c)| {
        case::mul_div_fails(a, b, c)
    });
}
