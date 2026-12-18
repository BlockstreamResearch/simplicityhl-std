use std::cmp::Ordering;

use simplex::elements::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::math::ops::ordered_inputs;
use crate::uint::num::UintFuzz;

use super::case::{self, ComparisonCase, ComparisonOp};

pub fn matches_reference<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: ComparisonOp,
) {
    accepts(context, (T::arb_any(), T::arb_any()), move |(a, b)| {
        case::reference::<C, T>(op, a, b)
    });
}

/// `a` is zero, which a uniform draw almost never gives; `b` must not matter.
pub fn zero<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: ComparisonOp,
) {
    accepts(context, T::arb_any(), move |b| {
        case::reference::<C, T>(op, T::ZERO, b)
    });
}

pub fn non_zero<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: ComparisonOp,
) {
    accepts(context, (T::arb_non_zero(), T::arb_any()), move |(a, b)| {
        case::reference::<C, T>(op, a, b)
    });
}

/// Operands with `a.cmp(&b) == ordering`.
pub fn ordered<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    ordering: Ordering,
    op: ComparisonOp,
) {
    accepts(context, ordered_inputs::<T>(ordering), move |(a, b)| {
        assert_eq!(a.cmp(&b), ordering, "{a:?} and {b:?} are not {ordering:?}");

        case::reference::<C, T>(op, a, b)
    });
}

/// `expected` is the opposite of the reference result.
pub fn rejects_wrong_expected<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: ComparisonOp,
) {
    rejects(context, (T::arb_any(), T::arb_any()), move |(a, b)| {
        case::negated::<C, T>(op, a, b)
    });
}
