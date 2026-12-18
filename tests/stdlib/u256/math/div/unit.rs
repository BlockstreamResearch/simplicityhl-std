use primitive_types::U256;

use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::u256::support::{POW_128, POW_255, halves, join, pairs, values, words};
use crate::uint::check::{accepted, check_all, rejected};

use super::case::{self, NORMALIZED, div_mod_u128, normalizer_reference};

fn non_zero_u64() -> impl Iterator<Item = u64> {
    words().into_iter().filter(|&b| b != 0).chain([2, 3])
}

fn non_zero_u128() -> impl Iterator<Item = u128> {
    halves().into_iter().filter(|&b| b != 0).chain([2, 3])
}

/// Divisors with a non-zero high word, which `algorithm_d_256_128` requires.
fn wide_u128() -> impl Iterator<Item = u128> {
    halves()
        .into_iter()
        .filter(|&b| b > u128::from(u64::MAX))
        .chain([NORMALIZED, (1 << 64) | 1])
}

// 0. calculate_normalizer_base_128

/// High halves below `2^127`, which are scaled up, and normalized ones, which give `1`.
#[simplex::unit]
fn calculate_normalizer_base_128_matches_reference(ctx: TestContext<UnitMode>) {
    let highs = [1, 2, 3, NORMALIZED - 1, NORMALIZED, u128::MAX];

    accepted(
        &ctx,
        highs.into_iter().flat_map(|high| {
            [0, u128::MAX].map(|low| case::calculate_normalizer_base_128_reference(join(high, low)))
        }),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_128_normalized_is_1(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        [POW_255, U256::MAX].map(|b| case::calculate_normalizer_base_128(b, 1)),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_128_rejects_zero_high_half(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        halves()
            .into_iter()
            .map(|low| case::calculate_normalizer_base_128_unguarded(U256::from(low))),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        [1, 3, NORMALIZED - 1, u128::MAX]
            .into_iter()
            .flat_map(|high| {
                let b = join(high, 0);
                let normalizer = normalizer_reference(b).unwrap();

                [normalizer ^ 1, normalizer ^ (1 << 127)]
                    .map(|wrong| case::calculate_normalizer_base_128(b, wrong))
            }),
    );
}

// 1. div_mod_256_64

#[simplex::unit]
fn div_mod_256_64_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values()
            .into_iter()
            .flat_map(|a| non_zero_u64().map(move |b| case::div_mod_256_64_reference(a, b))),
    );
}

#[simplex::unit]
fn div_mod_256_64_rejects_div_by_zero(ctx: TestContext<UnitMode>) {
    rejected(&ctx, values().into_iter().map(case::div_mod_256_64_by_zero));
}

#[simplex::unit]
fn div_mod_256_64_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            non_zero_u64().flat_map(move |b| {
                let (quotient, remainder) = a.div_mod(U256::from(b));
                let remainder = remainder.low_u64();

                [
                    case::div_mod_256_64(a, b, (quotient ^ U256::one(), remainder)),
                    case::div_mod_256_64(a, b, (quotient ^ POW_255, remainder)),
                    case::div_mod_256_64(a, b, (quotient, remainder ^ 1)),
                ]
            })
        }),
    );
}

// 2. algorithm_d_256_128

#[simplex::unit]
fn algorithm_d_256_128_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values()
            .into_iter()
            .flat_map(|a| wide_u128().map(move |b| case::algorithm_d_256_128_reference(a, b))),
    );
}

#[simplex::unit]
fn algorithm_d_256_128_a_equal_b(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        wide_u128().map(|b| case::algorithm_d_256_128(U256::from(b), b, (U256::one(), 0))),
    );
}

/// The divisor must not fit in a word, a zero one included.
#[simplex::unit]
fn algorithm_d_256_128_rejects_narrow_divisor(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            words()
                .into_iter()
                .map(move |b| case::algorithm_d_256_128_unguarded(a, u128::from(b)))
        }),
    );
}

#[simplex::unit]
fn algorithm_d_256_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            wide_u128().flat_map(move |b| {
                let (quotient, remainder) = div_mod_u128(a, b);

                [
                    case::algorithm_d_256_128(a, b, (quotient ^ U256::one(), remainder)),
                    case::algorithm_d_256_128(a, b, (quotient, remainder ^ 1)),
                    case::algorithm_d_256_128(a, b, (quotient, remainder ^ (1 << 127))),
                ]
            })
        }),
    );
}

// 3. div_mod_256_128

/// Both branches: a divisor that fits in a word goes to `div_mod_256_64`.
#[simplex::unit]
fn div_mod_256_128_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values()
            .into_iter()
            .flat_map(|a| non_zero_u128().map(move |b| case::div_mod_256_128_reference(a, b))),
    );
}

#[simplex::unit]
fn div_mod_256_128_rejects_div_by_zero(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().map(case::div_mod_256_128_by_zero),
    );
}

#[simplex::unit]
fn div_mod_256_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            [3, u128::MAX].into_iter().flat_map(move |b| {
                let (quotient, remainder) = div_mod_u128(a, b);

                [
                    case::div_mod_256_128(a, b, (quotient ^ U256::one(), remainder)),
                    case::div_mod_256_128(a, b, (quotient, remainder ^ 1)),
                ]
            })
        }),
    );
}

// 4. div_mod_256

/// One case per branch of `div_mod_256`.
fn div_mod_branches() -> [(U256, U256); 15] {
    let small = U256::from(u128::MAX);

    [
        // a < b
        (U256::zero(), U256::one()),
        (U256::from(5), U256::MAX),
        (join(1, 0), join(1, u128::MAX)),
        // both fit in a half
        (small, U256::one()),
        (small, U256::from(3)),
        (U256::from(7), U256::from(7)),
        // equal high halves, a >= b
        (join(5, u128::MAX), join(5, 0)),
        (U256::MAX, U256::MAX - 1),
        // b fits in a half, a does not
        (U256::MAX, U256::from(3)),
        (POW_128, U256::from(2)),
        // both wide: Algorithm D
        (U256::MAX, POW_128),
        (U256::MAX, join(1, u128::MAX)),
        (join(u128::MAX, 0), join(NORMALIZED, 1)),
        // b fits in a half: a base 2^64 quotient digit estimated one too large
        (POW_255, (U256::one() << 127) + (U256::one() << 64) - 1),
        // both wide: the quotient digit estimated as 2, one too large, and corrected
        (join(NORMALIZED, 0), join(NORMALIZED >> 1, NORMALIZED - 1)),
    ]
}

#[simplex::unit]
fn div_mod_256_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs()
            .filter(|&(_, b)| !b.is_zero())
            .chain(div_mod_branches())
            .map(|(a, b)| case::div_mod_256_reference(a, b)),
    );
}

#[simplex::unit]
fn div_mod_256_rejects_div_by_zero(ctx: TestContext<UnitMode>) {
    rejected(&ctx, values().into_iter().map(case::div_mod_256_by_zero));
}

#[simplex::unit]
fn div_mod_256_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        div_mod_branches().into_iter().flat_map(|(a, b)| {
            let (quotient, remainder) = a.div_mod(b);

            [
                case::div_mod_256(a, b, (quotient ^ U256::one(), remainder)),
                case::div_mod_256(a, b, (quotient, remainder ^ U256::one())),
            ]
        }),
    );
}

// Every arm `unwrap`s `expected`.
#[simplex::unit]
fn rejects_missing_expected(ctx: TestContext<UnitMode>) {
    let seven = U256::from(7);

    let cases = [
        case::calculate_normalizer_base_128_reference(POW_128),
        case::div_mod_256_64_reference(seven, 2),
        case::algorithm_d_256_128_reference(U256::MAX, 1 << 64),
        case::div_mod_256_128_reference(seven, 2),
        case::div_mod_256_reference(seven, U256::from(2)),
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
