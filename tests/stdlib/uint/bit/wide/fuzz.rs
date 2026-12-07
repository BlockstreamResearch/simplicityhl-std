use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::num::UintFuzz;

use super::case::{self, Operands, WideBitCase, WideBitOp};

pub fn matches_reference<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    accepts(context, arb_inputs::<T>(op), move |operands| {
        case::reference::<C, T>(op, operands)
    });
}

/// `expected` differs from the result in one random bit.
pub fn rejects_wrong_expected<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    let inputs = (arb_inputs::<T>(op), 0..op.result_bits::<T>());

    rejects(context, inputs, move |(operands, bit)| {
        case::wrong_bit::<C, T>(op, operands, bit)
    });
}

pub fn equal_operands<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    accepts(context, T::arb_any(), move |a| {
        case::reference::<C, T>(op, Operands::Values(a, a))
    });
}

/// Operands that differ in exactly one bit, the closest that unequal values get.
pub fn one_bit_apart<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    accepts(context, (T::arb_any(), 0..T::BITS), move |(a, bit)| {
        case::reference::<C, T>(op, Operands::Values(a, a ^ (T::ONE << bit)))
    });
}

/// Shifts that keep some bits of the value: below the width, or every byte for a width past it.
pub fn within_width<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    let last = u8::try_from(T::BITS - 1).unwrap_or(u8::MAX);
    let inputs = (0..=last, T::arb_any());

    accepts(context, inputs, move |(shift, b)| {
        case::reference::<C, T>(op, Operands::Shift(shift, b))
    });
}

pub fn by_zero<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    accepts(context, T::arb_any(), move |b| {
        case::reference::<C, T>(op, Operands::Shift(0, b))
    });
}

pub fn shift_by_width_or_more<C: WideBitCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: WideBitOp,
) {
    let first = u8::try_from(T::BITS).expect("the width leaves shift amounts past it in a byte");
    let inputs = (prop_oneof![Just(first), first..=u8::MAX], T::arb_any());

    accepts(context, inputs, move |(shift, b)| {
        case::reference::<C, T>(op, Operands::Shift(shift, b))
    });
}

/// Generates arbitrary inputs according to the `Operands` behaviour.
fn arb_inputs<T: UintFuzz>(op: WideBitOp) -> BoxedStrategy<Operands<T>> {
    match op.is_shift() {
        true => (any::<u8>(), T::arb_any())
            .prop_map(|(shift, b)| Operands::Shift(shift, b))
            .boxed(),
        false => (T::arb_any(), T::arb_any())
            .prop_map(|(a, b)| Operands::Values(a, b))
            .boxed(),
    }
}
