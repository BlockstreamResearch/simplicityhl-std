use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case;

fn arb_u16() -> impl Strategy<Value = u16> {
    any::<u16>()
}

fn arb_fits_u1() -> impl Strategy<Value = u16> {
    0..=1_u16
}

fn arb_overflows_u1() -> impl Strategy<Value = u16> {
    2..=u16::MAX
}

fn arb_fits_u8() -> impl Strategy<Value = u16> {
    0..=u16::from(u8::MAX)
}

fn arb_overflows_u8() -> impl Strategy<Value = u16> {
    u16::from(u8::MAX) + 1..=u16::MAX
}

// 0. u16_to_u32
#[simplex::fuzz]
fn u16_to_u32_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u16(), case::u16_to_u32_preserves);
}

// 1. u16_to_u64
#[simplex::fuzz]
fn u16_to_u64_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u16(), case::u16_to_u64_preserves);
}

// 2. u16_to_u128
#[simplex::fuzz]
fn u16_to_u128_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u16(), case::u16_to_u128_preserves);
}

// 3. u16_to_u256
#[simplex::fuzz]
fn u16_to_u256_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u16(), case::u16_to_u256_preserves);
}

// 4. split_u16_into_u8
#[simplex::fuzz]
fn split_u16_into_u8_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u16(), case::split_u16_into_u8_preserves);
}

// 5. safe_u16_to_u1
#[simplex::fuzz]
fn safe_u16_to_u1_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u1(), case::safe_u16_to_u1_preserves);
}

#[simplex::fuzz]
fn safe_u16_to_u1_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u1(), case::safe_u16_to_u1_preserves);
}

// 6. safe_u16_to_u8
#[simplex::fuzz]
fn safe_u16_to_u8_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u8(), case::safe_u16_to_u8_preserves);
}

#[simplex::fuzz]
fn safe_u16_to_u8_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u8(), case::safe_u16_to_u8_preserves);
}
