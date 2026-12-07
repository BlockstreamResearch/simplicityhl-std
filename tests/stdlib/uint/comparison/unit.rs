use crate::common::core::Expect::{self, AssertFailed};
use crate::uint::check::check_all;
use crate::uint::num::UintFuzz;

use super::case::{self, ComparisonCase, ComparisonOp};

pub fn matches_reference<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp) {
    check_all(pairs::<T>().map(|(a, b)| (case::reference::<C, T>(op, a, b), Expect::Ok)));
}

pub fn rejects_wrong_expected<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp) {
    check_all(pairs::<T>().map(|(a, b)| (case::negated::<C, T>(op, a, b), AssertFailed)));
}

fn pairs<T: UintFuzz>() -> impl Iterator<Item = (T, T)> {
    let upper = T::MUL_BOUND;
    let lower = T::MUL_BOUND - T::ONE;

    [
        (T::ZERO, T::ZERO),
        (T::ZERO, T::ONE),
        (T::ONE, T::ZERO),
        (T::MAX - T::ONE, T::MAX),
        (T::MAX, T::MAX - T::ONE),
        (T::MAX, T::MAX),
        (upper, lower),
        (lower, upper),
        (upper, upper),
    ]
    .into_iter()
}
