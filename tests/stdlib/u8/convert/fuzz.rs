use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case;

fn arb_u8() -> impl Strategy<Value = u8> {
    any::<u8>()
}

fn arb_fits_u1() -> impl Strategy<Value = u8> {
    0..=1_u8
}

fn arb_overflows_u1() -> impl Strategy<Value = u8> {
    2..=u8::MAX
}

// 0. u8_to_u16
#[simplex::fuzz]
fn u8_to_u16_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::u8_to_u16_preserves);
}

// 1. u8_to_u32
#[simplex::fuzz]
fn u8_to_u32_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::u8_to_u32_preserves);
}

// 2. u8_to_u64
#[simplex::fuzz]
fn u8_to_u64_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::u8_to_u64_preserves);
}

// 3. u8_to_u128
#[simplex::fuzz]
fn u8_to_u128_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::u8_to_u128_preserves);
}

// 4. u8_to_u256
#[simplex::fuzz]
fn u8_to_u256_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::u8_to_u256_preserves);
}

// 5. split_u8_into_u1
#[simplex::fuzz]
fn split_u8_into_u1_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u8(), case::split_u8_into_u1_preserves);
}

// 6. safe_u8_to_u1
#[simplex::fuzz]
fn safe_u8_to_u1_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u1(), case::safe_u8_to_u1_preserves);
}

#[simplex::fuzz]
fn safe_u8_to_u1_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u1(), case::safe_u8_to_u1_preserves);
}
