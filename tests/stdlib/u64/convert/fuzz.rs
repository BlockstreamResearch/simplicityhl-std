use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case;

fn arb_u64() -> impl Strategy<Value = u64> {
    any::<u64>()
}

fn arb_fits_u1() -> impl Strategy<Value = u64> {
    0..=1_u64
}

fn arb_overflows_u1() -> impl Strategy<Value = u64> {
    2..=u64::MAX
}

fn arb_fits_u8() -> impl Strategy<Value = u64> {
    0..=u64::from(u8::MAX)
}

fn arb_overflows_u8() -> impl Strategy<Value = u64> {
    u64::from(u8::MAX) + 1..=u64::MAX
}

fn arb_fits_u16() -> impl Strategy<Value = u64> {
    0..=u64::from(u16::MAX)
}

fn arb_overflows_u16() -> impl Strategy<Value = u64> {
    u64::from(u16::MAX) + 1..=u64::MAX
}

fn arb_fits_u32() -> impl Strategy<Value = u64> {
    0..=u64::from(u32::MAX)
}

fn arb_overflows_u32() -> impl Strategy<Value = u64> {
    u64::from(u32::MAX) + 1..=u64::MAX
}

// 0. u64_to_u128
#[simplex::fuzz]
fn u64_to_u128_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u64(), case::u64_to_u128_preserves);
}

// 1. u64_to_u256
#[simplex::fuzz]
fn u64_to_u256_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u64(), case::u64_to_u256_preserves);
}

// 2. split_u64_into_u8
#[simplex::fuzz]
fn split_u64_into_u8_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u64(), case::split_u64_into_u8_preserves);
}

// 3. split_u64_into_u16
#[simplex::fuzz]
fn split_u64_into_u16_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u64(), case::split_u64_into_u16_preserves);
}

// 4. split_u64_into_u32
#[simplex::fuzz]
fn split_u64_into_u32_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u64(), case::split_u64_into_u32_preserves);
}

// 5. safe_u64_to_u1
#[simplex::fuzz]
fn safe_u64_to_u1_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u1(), case::safe_u64_to_u1_preserves);
}

#[simplex::fuzz]
fn safe_u64_to_u1_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u1(), case::safe_u64_to_u1_preserves);
}

// 6. safe_u64_to_u8
#[simplex::fuzz]
fn safe_u64_to_u8_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u8(), case::safe_u64_to_u8_preserves);
}

#[simplex::fuzz]
fn safe_u64_to_u8_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(&context, arb_overflows_u8(), case::safe_u64_to_u8_preserves);
}

// 7. safe_u64_to_u16
#[simplex::fuzz]
fn safe_u64_to_u16_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u16(), case::safe_u64_to_u16_preserves);
}

#[simplex::fuzz]
fn safe_u64_to_u16_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_overflows_u16(),
        case::safe_u64_to_u16_preserves,
    );
}

// 8. safe_u64_to_u32
#[simplex::fuzz]
fn safe_u64_to_u32_preserves_fitting_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fits_u32(), case::safe_u64_to_u32_preserves);
}

#[simplex::fuzz]
fn safe_u64_to_u32_rejects_overflow(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_overflows_u32(),
        case::safe_u64_to_u32_preserves,
    );
}
