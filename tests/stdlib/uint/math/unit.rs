use crate::common::core::Expect::{AssertFailed, PrunedBranch};
use crate::common::uint::CommonOp::*;
use crate::uint::num::UintFuzz;

use super::case::MathCase;

// A wrong value fails as `AssertFailed`. `unwrap(None)` fails as `PrunedBranch`: a safe op
// that overflows, or a `Some` expected from a checked op that returns `None`.

pub fn checked_add_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(CheckedAdd, T::HALF_MAX, T::HALF_MAX, Some(T::MAX - T::ONE)).accepts();
    C::new(CheckedAdd, T::MAX, T::ZERO, Some(T::MAX)).accepts();
    C::new(CheckedAdd, T::MAX, T::ONE, None).accepts();
    C::new(CheckedAdd, T::MAX, T::MAX, None).accepts();
    C::new(CheckedAdd, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
    C::new(CheckedAdd, T::ONE, T::ONE, None).rejects(AssertFailed);
    C::new(CheckedAdd, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
}

pub fn add_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Add, T::MAX, T::ZERO, Some(T::MAX)).accepts();
    C::new(Add, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
    C::new(Add, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
}

pub fn checked_sub_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(CheckedSub, T::MAX, T::MAX, Some(T::ZERO)).accepts();
    C::new(CheckedSub, T::MAX, T::ZERO, Some(T::MAX)).accepts();
    C::new(CheckedSub, T::ZERO, T::ONE, None).accepts();
    C::new(CheckedSub, T::ZERO, T::MAX, None).accepts();
    C::new(CheckedSub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
    C::new(CheckedSub, T::ONE, T::ZERO, None).rejects(AssertFailed);
}

pub fn sub_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Sub, T::ONE, T::ONE, Some(T::ZERO)).accepts();
    C::new(Sub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
    C::new(Sub, T::MAX, T::ONE, Some(T::MAX)).rejects(AssertFailed);
}

pub fn checked_mul_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    let below = T::MUL_BOUND - T::ONE;
    let two = T::ONE + T::ONE;

    C::new(CheckedMul, below, below, Some(below * below)).accepts();
    C::new(CheckedMul, T::MAX, T::ONE, Some(T::MAX)).accepts();
    C::new(CheckedMul, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
    C::new(CheckedMul, T::MUL_BOUND, T::MUL_BOUND, None).accepts();
    C::new(CheckedMul, T::MAX, two, None).accepts();
    C::new(CheckedMul, T::MAX, two, Some(T::MAX - T::ONE)).rejects(PrunedBranch);
    C::new(CheckedMul, T::ONE, T::ONE, Some(T::ZERO)).rejects(AssertFailed);
}

pub fn mul_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Mul, T::MAX, T::ONE, Some(T::MAX)).accepts();
    C::new(Mul, T::MUL_BOUND, T::MUL_BOUND, Some(T::ZERO)).rejects(PrunedBranch);
}

pub fn checked_div_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(CheckedDiv, T::MAX, T::ONE, Some(T::MAX)).accepts();
    C::new(CheckedDiv, T::MAX, T::MAX, Some(T::ONE)).accepts();
    C::new(CheckedDiv, T::ONE, T::MAX, Some(T::ZERO)).accepts();
    C::new(CheckedDiv, T::MAX, T::ZERO, None).accepts();
    C::new(CheckedDiv, T::ZERO, T::ZERO, None).accepts();
    C::new(CheckedDiv, T::MAX, T::ZERO, Some(T::ZERO)).rejects(PrunedBranch);
    C::new(CheckedDiv, T::MAX, T::ONE, None).rejects(AssertFailed);
}

pub fn div_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Div, T::MAX, T::MAX, Some(T::ONE)).accepts();
    C::new(Div, T::MAX, T::ZERO, Some(T::ZERO)).rejects(T::DIV_BY_ZERO);
}

pub fn gt_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Gt, T::MAX, T::MAX - T::ONE, Some(T::ZERO)).accepts();
    C::new(Gt, T::ONE, T::ZERO, Some(T::ZERO)).accepts();
    C::new(Gt, T::MAX, T::MAX, None).accepts();
    C::new(Gt, T::ZERO, T::ZERO, None).accepts();
    C::new(Gt, T::ZERO, T::MAX, None).accepts();
    C::new(Gt, T::MAX, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
}

pub fn ge_boundaries<C: MathCase<Uint = T>, T: UintFuzz>() {
    C::new(Ge, T::MAX, T::MAX, Some(T::ZERO)).accepts();
    C::new(Ge, T::ZERO, T::ZERO, Some(T::ZERO)).accepts();
    C::new(Ge, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
    C::new(Ge, T::MAX - T::ONE, T::MAX, None).accepts();
    C::new(Ge, T::MAX - T::ONE, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
}
