use simplex::fuzz::proptest::prelude::{Just, any};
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

fn arb_result_overflow() -> impl Strategy<Value = (u64, u64, u64)> {
    (2..=u64::MAX).prop_flat_map(|a| (Just(a), Just(u64::MAX), 1..a))
}

fn arb_zero_divisor() -> impl Strategy<Value = (u64, u64, u64)> {
    (arb_u64(), arb_u64(), Just(0))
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
        case::mul_div_fails(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_64_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_zero_divisor(), |(a, b, c)| {
        case::mul_div_fails(a, b, c)
    });
}
