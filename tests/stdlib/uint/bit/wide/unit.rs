use crate::common::core::Expect::{self, AssertFailed, PrunedBranch};
use crate::uint::check::check_all;
use crate::uint::num::UintFuzz;

use super::case::{self, Operands, WideBitCase, WideBitOp};

/// Every pair of [`sample_widths`], or every sample shifted by every [`shifts`] amount.
pub fn matches_reference<C: WideBitCase<Uint = T>, T: UintFuzz>(op: WideBitOp) {
    check_all(inputs::<T>(op).map(|operands| (case::reference::<C, T>(op, operands), Expect::Ok)));
}

/// For each input, modifies `expected` with one bit flipped, where each case must fail its assertion.
pub fn rejects_wrong_expected<C: WideBitCase<Uint = T>, T: UintFuzz>(op: WideBitOp) {
    let bits = op.result_bits::<T>();

    let flipped_bits = if bits == 1 {
        vec![0]
    } else {
        vec![0, bits - 1]
    };

    check_all(inputs::<T>(op).flat_map(|operands| {
        flipped_bits
            .clone()
            .into_iter()
            .map(move |bit| (case::wrong_bit::<C, T>(op, operands, bit), AssertFailed))
    }));
}

pub fn rejects_missing_expected<C: WideBitCase<Uint = T>, T: UintFuzz>(op: WideBitOp) {
    check_all(
        inputs::<T>(op)
            .map(|operands| (case::missing_expected::<C, T>(op, operands), PrunedBranch)),
    );
}

fn inputs<T: UintFuzz>(op: WideBitOp) -> Box<dyn Iterator<Item = Operands<T>>> {
    match op.is_shift() {
        true => Box::new(shifts::<T>().flat_map(|shift| {
            sample_widths::<T>()
                .into_iter()
                .map(move |b| Operands::Shift(shift, b))
        })),
        false => Box::new(sample_widths::<T>().into_iter().flat_map(|a| {
            sample_widths::<T>()
                .into_iter()
                .map(move |b| Operands::Values(a, b))
        })),
    }
}

/// Sorts and filters sample shifts for `T` type unit testing.
fn shifts<T: UintFuzz>() -> impl Iterator<Item = u8> {
    let mut shifts: Vec<u8> = sample_shifts::<T>()
        .into_iter()
        .filter_map(|shift| u8::try_from(shift).ok())
        .collect();

    shifts.sort_unstable();
    shifts.dedup();

    shifts.into_iter()
}

#[inline]
fn sample_widths<T: UintFuzz>() -> Vec<T> {
    let low_half = T::MUL_BOUND - T::ONE;

    vec![T::ZERO, T::ONE, low_half, T::MAX ^ low_half, T::MAX]
}

#[inline]
fn sample_shifts<T: UintFuzz>() -> Vec<u32> {
    vec![0, 1, T::BITS / 2, T::BITS - 1, T::BITS, u32::from(u8::MAX)]
}
