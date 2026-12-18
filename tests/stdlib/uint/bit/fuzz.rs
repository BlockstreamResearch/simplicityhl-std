use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::num::UintFuzz;

use super::case::{self, BitCase, BitOp, Operands};

pub fn matches_reference<C: BitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: BitOp,
) {
    accepts(context, arb_inputs::<T>(op), move |operands| {
        case::reference::<C, T>(op, operands)
    });
}

/// `expected` differs from the result in one random bit.
pub fn rejects_wrong_expected<C: BitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: BitOp,
) {
    let inputs = (arb_inputs::<T>(op), 0..op.result_bits(C::BITS));

    rejects(context, inputs, move |(operands, bit)| {
        case::wrong_bit::<C, T>(op, operands, bit)
    });
}

pub fn equal_operands<C: BitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: BitOp,
) {
    accepts(context, T::arb_any(), move |a| {
        case::reference::<C, T>(op, Operands::Values(a, a))
    });
}

/// Operands that differ in exactly one bit, the closest that unequal values get.
pub fn one_bit_apart<C: BitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: BitOp,
) {
    accepts(context, (T::arb_any(), 0..C::BITS), move |(a, bit)| {
        case::reference::<C, T>(op, Operands::Values(a, a ^ (T::ONE << bit)))
    });
}

/// Shifts that keep some bits of the value.
pub fn within_width<C: BitCase<Uint = T>, T: UintFuzz>(context: &TestContext<FuzzMode>, op: BitOp) {
    let last = u8::try_from(C::BITS - 1).unwrap_or(u8::MAX);

    accepts(context, (0..=last, T::arb_any()), move |(shift, b)| {
        case::reference::<C, T>(op, Operands::Shift(shift, b))
    });
}

pub fn by_zero<C: BitCase<Uint = T>, T: UintFuzz>(context: &TestContext<FuzzMode>, op: BitOp) {
    accepts(context, T::arb_any(), move |b| {
        case::reference::<C, T>(op, Operands::Shift(0, b))
    });
}

pub fn shift_by_width_or_more<C: BitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: BitOp,
) {
    let first =
        u8::try_from(C::BITS).expect("a u8 shift never reaches this width, see `bit_tests!`");
    let inputs = (prop_oneof![Just(first), first..=u8::MAX], T::arb_any());

    accepts(context, inputs, move |(shift, b)| {
        case::reference::<C, T>(op, Operands::Shift(shift, b))
    });
}

fn arb_inputs<T: UintFuzz>(op: BitOp) -> BoxedStrategy<Operands<T>> {
    if op.is_shift() {
        (any::<u8>(), T::arb_any())
            .prop_map(|(shift, b)| Operands::Shift(shift, b))
            .boxed()
    } else {
        (T::arb_any(), T::arb_any())
            .prop_map(|(a, b)| Operands::Values(a, b))
            .boxed()
    }
}
