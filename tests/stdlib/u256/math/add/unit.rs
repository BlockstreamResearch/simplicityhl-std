use primitive_types::U256;

use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::common::case::DispatchCase;
use crate::u256::support::{halves, pairs, values};
use crate::uint::check::{accepted, check_all, rejected};
use crate::uint::wrong::wrong_flagged;

use super::case::{self, CARRY, NO_CARRY, add_reference};

// 0. add_256_carry

#[simplex::unit]
fn add_256_carry_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::add_256_carry_reference(a, b)),
    );
}

#[simplex::unit]
fn add_256_carry_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_flagged(add_reference(NO_CARRY, a, b))
                .map(|wrong| case::add_256_carry(a, b, wrong))
        }),
    );
}

// 1. add_256_128_carry

#[simplex::unit]
fn add_256_128_carry_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            halves()
                .into_iter()
                .map(move |b| case::add_256_128_carry_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn add_256_128_carry_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            halves().into_iter().flat_map(move |b| {
                wrong_flagged(add_reference(NO_CARRY, a, U256::from(b)))
                    .map(|wrong| case::add_256_128_carry(a, b, wrong))
            })
        }),
    );
}

// 2. full_add_256

#[simplex::unit]
fn full_add_256_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].map(|carry| case::full_add_256_reference(carry, a, b))
        }),
    );
}

#[simplex::unit]
fn full_add_256_carry_alone_overflows(ctx: TestContext<UnitMode>) {
    case::full_add_256(CARRY, U256::MAX, U256::zero(), (CARRY, U256::zero())).accepts(&ctx);
}

#[simplex::unit]
fn full_add_256_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].into_iter().flat_map(move |carry| {
                wrong_flagged(add_reference(carry, a, b))
                    .map(|wrong| case::full_add_256(carry, a, b, wrong))
            })
        }),
    );
}

/// The input carry must count: the result without it is wrong by one.
#[simplex::unit]
fn full_add_256_rejects_ignored_carry(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().map(|(a, b)| case::full_add_256(CARRY, a, b, add_reference(NO_CARRY, a, b))),
    );
}

// Every arm `unwrap`s `expected`.
#[simplex::unit]
fn rejects_missing_expected(ctx: TestContext<UnitMode>) {
    let (one, two) = (U256::one(), U256::from(2));

    let cases = [
        case::add_256_carry_reference(one, two),
        case::add_256_128_carry_reference(one, 2),
        case::full_add_256_reference(CARRY, one, two),
    ];

    check_all(
        &ctx,
        cases.map(|case| {
            (
                case.without_expected(),
                Outcome::Rejected(Rejection::Unwrap),
            )
        }),
    );
}
