use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case};

fn arb_u8() -> impl Strategy<Value = u8> {
    any::<u8>()
}

fn arb_fitting() -> impl Strategy<Value = (u8, u8, u8)> {
    (arb_u8(), arb_u8(), arb_u8()).prop_filter(
        "non-zero divisor and a quotient that fits u8",
        |&(a, b, c)| Case::expected_mul_div(a, b, c).is_some(),
    )
}

fn arb_non_zero_u8() -> impl Strategy<Value = u8> {
    1..=u8::MAX
}

fn arb_product_fits() -> impl Strategy<Value = (u8, u8, u8)> {
    (arb_non_zero_u8(), arb_non_zero_u8()).prop_map(|(a, c)| (a, u8::MAX / a, c))
}

fn arb_intermediate_overflow() -> impl Strategy<Value = (u8, u8, u8)> {
    (2..=u8::MAX).prop_flat_map(|a| (Just(a), Just(u8::MAX), a..=u8::MAX))
}

fn arb_result_overflow() -> impl Strategy<Value = (u8, u8, u8)> {
    (2..=u8::MAX).prop_flat_map(|a| (Just(a), Just(u8::MAX), 1..a))
}

fn arb_zero_divisor() -> impl Strategy<Value = (u8, u8, u8)> {
    (arb_u8(), arb_u8(), Just(0))
}

// 0. mul_div
#[simplex::fuzz]
fn mul_div_8_fitting(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fitting(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_8_product_is_u8(context: TestContext<FuzzMode>) {
    accepts(&context, arb_product_fits(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_8_intermediate_overflow(context: TestContext<FuzzMode>) {
    accepts(&context, arb_intermediate_overflow(), |(a, b, c)| {
        case::mul_div_fitting(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_8_rejects_result_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_result_overflow(), |(a, b, c)| {
        case::mul_div_fails(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_8_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_zero_divisor(), |(a, b, c)| {
        case::mul_div_fails(a, b, c)
    });
}
