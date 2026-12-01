use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, MAX};

fn arb_u4() -> impl Strategy<Value = u8> {
    0..=MAX
}

fn arb_fits_u1() -> impl Strategy<Value = u8> {
    0..=1_u8
}

fn arb_overflows_u1() -> impl Strategy<Value = u8> {
    2..=MAX
}

// 0. u4_to_u8
#[simplex::fuzz]
fn u4_to_u8_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u8_preserves);
}

// 1. u4_to_u16
#[simplex::fuzz]
fn u4_to_u16_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u16_preserves);
}

// 2. u4_to_u32
#[simplex::fuzz]
fn u4_to_u32_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u32_preserves);
}

// 3. u4_to_u64
#[simplex::fuzz]
fn u4_to_u64_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u64_preserves);
}

// 4. u4_to_u128
#[simplex::fuzz]
fn u4_to_u128_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u128_preserves);
}

// 5. u4_to_u256
#[simplex::fuzz]
fn u4_to_u256_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::u4_to_u256_preserves);
}

// 6. split_u4_into_u1
#[simplex::fuzz]
fn split_u4_into_u1_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), case::split_u4_into_u1_preserves);
}

// 7. safe_u4_to_u1
#[simplex::fuzz]
fn safe_u4_to_u1_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u1(), case::safe_u4_to_u1_preserves);
}

#[simplex::fuzz]
fn safe_u4_to_u1_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u1(), case::safe_u4_to_u1_preserves);
}
