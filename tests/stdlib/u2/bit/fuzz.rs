use simplex::fuzz::proptest::strategy::Strategy;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};

use super::case::{self, Case, MAX};

fn arb_u2() -> impl Strategy<Value = u8> {
    0..=MAX
}

fn arb_pair() -> impl Strategy<Value = (u8, u8)> {
    (arb_u2(), arb_u2())
}

fn arb_distinct() -> impl Strategy<Value = (u8, u8)> {
    arb_pair().prop_filter("distinct values", |(a, b)| a != b)
}

// 0. and_2
#[simplex::fuzz]
fn and_2_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::and_2_valid(a, b));
}

// 1. or_2
#[simplex::fuzz]
fn or_2_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::or_2_valid(a, b));
}

// 2. eq_2
#[simplex::fuzz]
fn eq_2_true(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u2(), |a| Case::eq_2(a, a, true));
}

#[simplex::fuzz]
fn eq_2_valid(context: TestContext<FuzzMode>) {
    accepts(&context, arb_pair(), |(a, b)| case::eq_2_valid(a, b));
}

#[simplex::fuzz]
fn eq_2_rejects_distinct_as_equal(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct(), |(a, b)| Case::eq_2(a, b, true));
}
