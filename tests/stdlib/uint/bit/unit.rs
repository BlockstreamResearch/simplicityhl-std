use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::uint::check::{EXHAUSTIVE_BITS, check_all, edge_pairs, edges};
use crate::uint::num::UintFuzz;

use super::case::{self, BitCase, BitOp, Operands};

pub fn matches_reference<C: BitCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    op: BitOp,
) {
    check_all(
        ctx,
        inputs::<C, T>(op)
            .map(|operands| (case::reference::<C, T>(op, operands), Outcome::Accepted)),
    );
}

/// Flips result bits one at a time, all of them on a small domain, otherwise the lowest and
/// the highest, so a check missing on any end of the result is caught.
pub fn rejects_wrong_expected<C: BitCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    op: BitOp,
) {
    let bits = op.result_bits(C::BITS);
    let flipped_bits: Vec<u32> = if bits <= EXHAUSTIVE_BITS {
        (0..bits).collect()
    } else {
        vec![0, bits - 1]
    };

    check_all(
        ctx,
        inputs::<C, T>(op).flat_map(|operands| {
            flipped_bits.clone().into_iter().map(move |bit| {
                (
                    case::wrong_bit::<C, T>(op, operands, bit),
                    Outcome::Rejected(Rejection::Assertion),
                )
            })
        }),
    );
}

pub fn rejects_missing_expected<C: BitCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    op: BitOp,
) {
    check_all(
        ctx,
        inputs::<C, T>(op).map(|operands| {
            (
                case::missing_expected::<C, T>(op, operands),
                Outcome::Rejected(Rejection::Unwrap),
            )
        }),
    );
}

/// Every pair of [`edges`], or every edge shifted by every [`shifts`] amount.
fn inputs<C: BitCase<Uint = T>, T: UintFuzz>(op: BitOp) -> Box<dyn Iterator<Item = Operands<T>>> {
    if op.is_shift() {
        Box::new(shifts(C::BITS).flat_map(|shift| {
            edges::<T>(C::BITS)
                .into_iter()
                .map(move |b| Operands::Shift(shift, b))
        }))
    } else {
        Box::new(edge_pairs::<T>(C::BITS).map(|(a, b)| Operands::Values(a, b)))
    }
}

/// No shift, one bit, half and all but one of the width, the width and the largest amount.
fn shifts(bits: u32) -> impl Iterator<Item = u8> {
    let mut shifts: Vec<u8> = [0, 1, bits / 2, bits - 1, bits, u32::from(u8::MAX)]
        .into_iter()
        .filter_map(|shift| u8::try_from(shift).ok())
        .collect();

    shifts.sort_unstable();
    shifts.dedup();

    shifts.into_iter()
}
