use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::accepts;

use super::case;

fn arb_u1() -> impl Strategy<Value = u8> {
    any::<bool>().prop_map(u8::from)
}

// 0. u1_to_u8
#[simplex::fuzz]
fn u1_to_u8_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u8_preserves);
}

// 1. u1_to_u16
#[simplex::fuzz]
fn u1_to_u16_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u16_preserves);
}

// 2. u1_to_u32
#[simplex::fuzz]
fn u1_to_u32_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u32_preserves);
}

// 3. u1_to_u64
#[simplex::fuzz]
fn u1_to_u64_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u64_preserves);
}

// 4. u1_to_u128
#[simplex::fuzz]
fn u1_to_u128_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u128_preserves);
}

// 5. u1_to_u256
#[simplex::fuzz]
fn u1_to_u256_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_u256_preserves);
}

// 6. u1_to_bool
#[simplex::fuzz]
fn u1_to_bool_preserves_value(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), case::u1_to_bool_preserves);
}
