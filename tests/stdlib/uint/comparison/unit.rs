use crate::common::core::Expect::{self, AssertFailed};
use crate::uint::check::{check_all, edge_pairs};
use crate::uint::num::UintFuzz;

use super::case::{self, ComparisonCase, ComparisonOp};

pub fn matches_reference<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp) {
    check_all(
        edge_pairs::<T>(T::BITS).map(|(a, b)| (case::reference::<C, T>(op, a, b), Expect::Ok)),
    );
}

pub fn rejects_wrong_expected<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp) {
    check_all(
        edge_pairs::<T>(T::BITS).map(|(a, b)| (case::negated::<C, T>(op, a, b), AssertFailed)),
    );
}
