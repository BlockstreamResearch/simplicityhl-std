use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::common::uint::CommonOp::*;
use crate::uint::num::UintFuzz;

use super::case::MathCase;

// A wrong value fails as `Rejection::Assertion`. `unwrap(None)` fails as `Rejection::Unwrap`:
// a safe op that overflows, or a `Some` expected from a checked op that returns `None`.

pub fn checked_add_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(CheckedAdd, T::HALF_MAX, T::HALF_MAX, Some(T::MAX - T::ONE)).accepts(ctx);
    C::new(CheckedAdd, T::MAX, T::ZERO, Some(T::MAX)).accepts(ctx);
    C::new(CheckedAdd, T::MAX, T::ONE, None).accepts(ctx);
    C::new(CheckedAdd, T::MAX, T::MAX, None).accepts(ctx);
    C::new(CheckedAdd, T::MAX, T::ONE, Some(T::ZERO)).rejects(ctx, Rejection::Unwrap);
    C::new(CheckedAdd, T::ONE, T::ONE, None).rejects(ctx, Rejection::Assertion);
    C::new(CheckedAdd, T::ONE, T::ONE, Some(T::ONE)).rejects(ctx, Rejection::Assertion);
}

pub fn add_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Add, T::MAX, T::ZERO, Some(T::MAX)).accepts(ctx);
    C::new(Add, T::MAX, T::ONE, Some(T::ZERO)).rejects(ctx, Rejection::Unwrap);
    C::new(Add, T::ONE, T::ONE, Some(T::ONE)).rejects(ctx, Rejection::Assertion);
}

pub fn checked_sub_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(CheckedSub, T::MAX, T::MAX, Some(T::ZERO)).accepts(ctx);
    C::new(CheckedSub, T::MAX, T::ZERO, Some(T::MAX)).accepts(ctx);
    C::new(CheckedSub, T::ZERO, T::ONE, None).accepts(ctx);
    C::new(CheckedSub, T::ZERO, T::MAX, None).accepts(ctx);
    C::new(CheckedSub, T::ZERO, T::ONE, Some(T::MAX)).rejects(ctx, Rejection::Unwrap);
    C::new(CheckedSub, T::ONE, T::ZERO, None).rejects(ctx, Rejection::Assertion);
}

pub fn sub_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Sub, T::ONE, T::ONE, Some(T::ZERO)).accepts(ctx);
    C::new(Sub, T::ZERO, T::ONE, Some(T::MAX)).rejects(ctx, Rejection::Unwrap);
    C::new(Sub, T::MAX, T::ONE, Some(T::MAX)).rejects(ctx, Rejection::Assertion);
}

pub fn checked_mul_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    let below = T::MUL_BOUND - T::ONE;
    let two = T::ONE + T::ONE;

    C::new(CheckedMul, below, below, Some(below * below)).accepts(ctx);
    C::new(CheckedMul, T::MAX, T::ONE, Some(T::MAX)).accepts(ctx);
    C::new(CheckedMul, T::MAX, T::ZERO, Some(T::ZERO)).accepts(ctx);
    C::new(CheckedMul, T::MUL_BOUND, T::MUL_BOUND, None).accepts(ctx);
    C::new(CheckedMul, T::MAX, two, None).accepts(ctx);
    C::new(CheckedMul, T::MAX, two, Some(T::MAX - T::ONE)).rejects(ctx, Rejection::Unwrap);
    C::new(CheckedMul, T::ONE, T::ONE, Some(T::ZERO)).rejects(ctx, Rejection::Assertion);
}

pub fn mul_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Mul, T::MAX, T::ONE, Some(T::MAX)).accepts(ctx);
    C::new(Mul, T::MUL_BOUND, T::MUL_BOUND, Some(T::ZERO)).rejects(ctx, Rejection::Unwrap);
}

pub fn checked_div_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(CheckedDiv, T::MAX, T::ONE, Some(T::MAX)).accepts(ctx);
    C::new(CheckedDiv, T::MAX, T::MAX, Some(T::ONE)).accepts(ctx);
    C::new(CheckedDiv, T::ONE, T::MAX, Some(T::ZERO)).accepts(ctx);
    C::new(CheckedDiv, T::MAX, T::ZERO, None).accepts(ctx);
    C::new(CheckedDiv, T::ZERO, T::ZERO, None).accepts(ctx);
    C::new(CheckedDiv, T::MAX, T::ZERO, Some(T::ZERO)).rejects(ctx, Rejection::Unwrap);
    C::new(CheckedDiv, T::MAX, T::ONE, None).rejects(ctx, Rejection::Assertion);
}

pub fn div_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Div, T::MAX, T::MAX, Some(T::ONE)).accepts(ctx);
    C::new(Div, T::MAX, T::ZERO, Some(T::ZERO)).rejects(ctx, T::DIV_BY_ZERO);
}

pub fn gt_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Gt, T::MAX, T::MAX - T::ONE, Some(T::ZERO)).accepts(ctx);
    C::new(Gt, T::ONE, T::ZERO, Some(T::ZERO)).accepts(ctx);
    C::new(Gt, T::MAX, T::MAX, None).accepts(ctx);
    C::new(Gt, T::ZERO, T::ZERO, None).accepts(ctx);
    C::new(Gt, T::ZERO, T::MAX, None).accepts(ctx);
    C::new(Gt, T::MAX, T::MAX, Some(T::ZERO)).rejects(ctx, Rejection::Assertion);
}

pub fn ge_boundaries<C: MathCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(Ge, T::MAX, T::MAX, Some(T::ZERO)).accepts(ctx);
    C::new(Ge, T::ZERO, T::ZERO, Some(T::ZERO)).accepts(ctx);
    C::new(Ge, T::MAX, T::ZERO, Some(T::ZERO)).accepts(ctx);
    C::new(Ge, T::MAX - T::ONE, T::MAX, None).accepts(ctx);
    C::new(Ge, T::MAX - T::ONE, T::MAX, Some(T::ZERO)).rejects(ctx, Rejection::Assertion);
}
