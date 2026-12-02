use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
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

/// `a * b / c > MAX`, with `c` biased towards the largest such divisor, where the
/// quotient exceeds `MAX` by the least.
fn arb_result_overflow() -> impl Strategy<Value = (u8, u8, u8)> {
    (arb_u8(), arb_u8())
        .prop_filter("the product exceeds u8", |&(a, b)| {
            u16::from(a) * u16::from(b) > u16::from(u8::MAX)
        })
        .prop_flat_map(|(a, b)| {
            let max_c = u8::try_from((u16::from(a) * u16::from(b)) >> u8::BITS)
                .expect("the product is below 2^16");

            (Just(a), Just(b), prop_oneof![Just(max_c), 1..=max_c])
        })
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
        case::mul_div_overflows(a, b, c)
    });
}

#[simplex::fuzz]
fn mul_div_8_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, (arb_u8(), arb_u8()), |(a, b)| {
        case::mul_div_by_zero(a, b)
    });
}
