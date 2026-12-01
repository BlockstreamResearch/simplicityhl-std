use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case, MAX};

fn arb_u4() -> impl Strategy<Value = u8> {
    0..=MAX
}

fn arb_pair() -> impl Strategy<Value = (u8, u8)> {
    (arb_u4(), arb_u4())
}

fn arb_distinct() -> impl Strategy<Value = (u8, u8)> {
    arb_pair().prop_filter("distinct values", |(a, b)| a != b)
}

// 0. and_4
#[simplex::fuzz]
fn and_4_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::and_4_valid(a, b));
}

// 1. or_4
#[simplex::fuzz]
fn or_4_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::or_4_valid(a, b));
}

// 2. eq_4
#[simplex::fuzz]
fn eq_4_true(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u4(), |a| Case::eq_4(a, a, true));
}

#[simplex::fuzz]
fn eq_4_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::eq_4_valid(a, b));
}

#[simplex::fuzz]
fn eq_4_rejects_distinct_as_equal(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct(), |(a, b)| Case::eq_4(a, b, true));
}
