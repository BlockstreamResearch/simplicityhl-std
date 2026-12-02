use crate::common::core::Expect::{self, AssertFailed, PrunedBranch};
use crate::uint::check::check_all;

use crate::uint::num::UintFuzz;

use super::case::{BitCase, BitOp};

pub fn matches_reference<C: BitCase>(op: BitOp) {
    check_all(all_pairs::<C>().map(|(a, b)| (C::new(op, a, b, op.apply(a, b)), Expect::Ok)));
}

/// Flips every result bit in turn, so a check missing on any bit is caught.
pub fn rejects_wrong_expected<C: BitCase>(op: BitOp) {
    check_all(all_pairs::<C>().flat_map(|(a, b)| {
        (0..op.result_bits(C::BITS))
            .map(move |bit| (C::new(op, a, b, op.apply(a, b) ^ (1 << bit)), AssertFailed))
    }));
}

pub fn rejects_missing_expected<C: BitCase>(op: BitOp) {
    check_all(all_pairs::<C>().map(|(a, b)| (C::without_expected(op, a, b), PrunedBranch)));
}

fn all_pairs<C: BitCase>() -> impl Iterator<Item = (u8, u8)> {
    let max = u8::max_of(C::BITS);

    (0..=max).flat_map(move |a| (0..=max).map(move |b| (a, b)))
}
