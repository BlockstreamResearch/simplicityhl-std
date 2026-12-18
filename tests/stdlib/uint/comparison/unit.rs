use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::uint::check::{check_all, edge_pairs};
use crate::uint::num::UintFuzz;

use super::case::{self, ComparisonCase, ComparisonOp};

pub fn matches_reference<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    op: ComparisonOp,
) {
    check_all(
        ctx,
        edge_pairs::<T>(T::BITS)
            .map(|(a, b)| (case::reference::<C, T>(op, a, b), Outcome::Accepted)),
    );
}

pub fn rejects_wrong_expected<C: ComparisonCase<Uint = T>, T: UintFuzz>(
    ctx: &TestContext<UnitMode>,
    op: ComparisonOp,
) {
    check_all(
        ctx,
        edge_pairs::<T>(T::BITS).map(|(a, b)| {
            (
                case::negated::<C, T>(op, a, b),
                Outcome::Rejected(Rejection::Assertion),
            )
        }),
    );
}
