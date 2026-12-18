use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::common::case::DispatchCase;
use crate::uint::check::{accepted, check_all, edge_pairs, edges, rejected};
use crate::uint::num::UintFuzz;
use crate::uint::wrong::{wrong_flagged, wrong_wide};

use super::case::{
    self, BORROW, CARRY, NO_BORROW, NO_CARRY, NORMALIZED, add_reference, join, sub_reference,
};

fn values() -> Vec<u128> {
    edges::<u128>(u128::BITS)
}

fn pairs() -> impl Iterator<Item = (u128, u128)> {
    edge_pairs::<u128>(u128::BITS)
}

/// Includes both sides of `NORMALIZED`, the top bit of a word.
fn words() -> Vec<u64> {
    edges::<u64>(u64::BITS)
}

fn non_zero_words() -> impl Iterator<Item = u64> {
    words().into_iter().filter(|&word| word != 0)
}

// 0. add_128_carry

#[simplex::unit]
fn add_128_carry_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::add_128_carry_reference(a, b)),
    );
}

#[simplex::unit]
fn add_128_carry_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_flagged(add_reference(NO_CARRY, a, b))
                .map(|wrong| case::add_128_carry(a, b, wrong))
        }),
    );
}

// 1. add_128_64_carry

#[simplex::unit]
fn add_128_64_carry_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            words()
                .into_iter()
                .map(move |b| case::add_128_64_carry_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn add_128_64_carry_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            words().into_iter().flat_map(move |b| {
                wrong_flagged(add_reference(NO_CARRY, a, u128::from(b)))
                    .map(|wrong| case::add_128_64_carry(a, b, wrong))
            })
        }),
    );
}

// 2. full_add_128

#[simplex::unit]
fn full_add_128_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].map(|carry| case::full_add_128_reference(carry, a, b))
        }),
    );
}

#[simplex::unit]
fn full_add_128_carry_alone_overflows(ctx: TestContext<UnitMode>) {
    case::full_add_128(CARRY, u128::MAX, 0, (CARRY, 0)).accepts(&ctx);
}

#[simplex::unit]
fn full_add_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].into_iter().flat_map(move |carry| {
                wrong_flagged(add_reference(carry, a, b))
                    .map(|wrong| case::full_add_128(carry, a, b, wrong))
            })
        }),
    );
}

/// The input carry must count: the result without it is wrong by one.
#[simplex::unit]
fn full_add_128_rejects_ignored_carry(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().map(|(a, b)| case::full_add_128(CARRY, a, b, add_reference(NO_CARRY, a, b))),
    );
}

// 3. sub_128_borrow

#[simplex::unit]
fn sub_128_borrow_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::sub_128_borrow_reference(a, b)),
    );
}

#[simplex::unit]
fn sub_128_borrow_word_boundaries(ctx: TestContext<UnitMode>) {
    // Equal low words: no borrow from the low word into the high one.
    case::sub_128_borrow(join(7, 9), join(3, 9), (NO_BORROW, join(4, 0))).accepts(&ctx);

    // Low words that differ by a whole word.
    case::sub_128_borrow(
        join(3, u64::MAX),
        join(7, 0),
        (BORROW, join(u64::MAX - 3, u64::MAX)),
    )
    .accepts(&ctx);

    case::sub_128_borrow(u128::MAX, 0, (NO_BORROW, u128::MAX)).accepts(&ctx);
}

#[simplex::unit]
fn sub_128_borrow_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_flagged(sub_reference(NO_BORROW, a, b))
                .map(|wrong| case::sub_128_borrow(a, b, wrong))
        }),
    );
}

// 4. full_sub_128

#[simplex::unit]
fn full_sub_128_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].map(|borrow| case::full_sub_128_reference(borrow, a, b))
        }),
    );
}

#[simplex::unit]
fn full_sub_128_borrow_alone_underflows(ctx: TestContext<UnitMode>) {
    case::full_sub_128(BORROW, 5, 5, (BORROW, u128::MAX)).accepts(&ctx);
}

#[simplex::unit]
fn full_sub_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            [false, true].into_iter().flat_map(move |borrow| {
                wrong_flagged(sub_reference(borrow, a, b))
                    .map(|wrong| case::full_sub_128(borrow, a, b, wrong))
            })
        }),
    );
}

#[simplex::unit]
fn full_sub_128_rejects_ignored_borrow(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().map(|(a, b)| case::full_sub_128(BORROW, a, b, sub_reference(NO_BORROW, a, b))),
    );
}

// 5. mul_128_wide

#[simplex::unit]
fn mul_128_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::mul_128_wide_reference(a, b)),
    );
}

#[simplex::unit]
fn mul_128_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_wide(a.mul_wide(b), u128::BITS).map(|wrong| case::mul_128_wide(a, b, wrong))
        }),
    );
}

// 6. mul_128_64_wide

#[simplex::unit]
fn mul_128_64_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            words()
                .into_iter()
                .map(move |b| case::mul_128_64_wide_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn mul_128_64_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            words().into_iter().flat_map(move |b| {
                wrong_wide(a.mul_wide(u128::from(b)), u128::BITS)
                    .map(|wrong| case::mul_128_64_wide(a, b, wrong))
            })
        }),
    );
}

// 7. calculate_normalizer_base_64

#[simplex::unit]
fn calculate_normalizer_base_64_low_word(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        non_zero_words()
            .map(|b| case::calculate_normalizer_base_64_reference(u128::from(b), false)),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_64_high_word(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        non_zero_words().flat_map(|high| {
            [0, u64::MAX]
                .map(|low| case::calculate_normalizer_base_64_reference(join(high, low), true))
        }),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_64_rejects_high_word_with_low_selector(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        non_zero_words().flat_map(|high| {
            [0, 1, u64::MAX]
                .map(|low| case::calculate_normalizer_base_64_unguarded(join(high, low), false))
        }),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_64_rejects_zero_word(ctx: TestContext<UnitMode>) {
    let zero_high_words = words()
        .into_iter()
        .map(|low| case::calculate_normalizer_base_64_unguarded(u128::from(low), true));

    rejected(
        &ctx,
        zero_high_words.chain([case::calculate_normalizer_base_64_unguarded(0, false)]),
    );
}

#[simplex::unit]
fn calculate_normalizer_base_64_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        non_zero_words().flat_map(|word| {
            let low = u128::from(word);
            let high = join(word, 0);
            let norm_low = case::normalizer_reference(low, false).unwrap();
            let norm_high = case::normalizer_reference(high, true).unwrap();

            [
                case::calculate_normalizer_base_64(low, false, norm_low ^ 1),
                case::calculate_normalizer_base_64(high, true, norm_high ^ 1),
            ]
        }),
    );
}

// 8. estimate_quotient_digit_base_64

/// Normalized divisors and dividends whose top two digits are below the divisor, including
/// `u2 == v1`, where the first estimate is `2^64 - 1`: corrected down while `u1 + v1` fits in a
/// word, exact once it overflows.
fn digit_inputs() -> impl Iterator<Item = ((u64, u64, u64), (u64, u64))> {
    [NORMALIZED, u64::MAX].into_iter().flat_map(|v1| {
        [0, 1, u64::MAX].into_iter().flat_map(move |v0| {
            [0, v1 - 1, v1].into_iter().flat_map(move |u2| {
                [0, v0.saturating_sub(1), u64::MAX]
                    .into_iter()
                    .flat_map(move |u1| {
                        [0, u64::MAX]
                            .into_iter()
                            .map(move |u0| ((u2, u1, u0), (v1, v0)))
                            .filter(|&(u, v)| (u.0, u.1) < v)
                    })
            })
        })
    })
}

#[simplex::unit]
fn estimate_quotient_digit_base_64_matches_reference(ctx: TestContext<UnitMode>) {
    let inputs: Vec<_> = digit_inputs().collect();

    let remainder_overflows = |&((u2, u1, _), (v1, _)): &((u64, u64, u64), (u64, u64))| {
        (u2 == v1).then(|| u1.checked_add(v1).is_none())
    };

    assert!(
        inputs
            .iter()
            .any(|input| remainder_overflows(input) == Some(false)),
        "no case corrects the u2 == v1 estimate"
    );
    assert!(
        inputs
            .iter()
            .any(|input| remainder_overflows(input) == Some(true)),
        "no case keeps the u2 == v1 estimate"
    );

    accepted(
        &ctx,
        inputs
            .into_iter()
            .map(|(u, v)| case::estimate_quotient_digit_base_64_reference(u, v)),
    );
}

#[simplex::unit]
fn estimate_quotient_digit_base_64_rejects_wrong_digit(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        digit_inputs().flat_map(|(u, v)| {
            let digit = case::quotient_digit_reference(u, v);

            [digit ^ 1, digit ^ (1 << 63)]
                .map(|wrong| case::estimate_quotient_digit_base_64(u, v, wrong))
        }),
    );
}

// 9. div_mod_128_64

#[simplex::unit]
fn div_mod_128_64_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            non_zero_words()
                .chain([2, 3])
                .map(move |b| case::div_mod_128_64_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn div_mod_128_64_rejects_div_by_zero(ctx: TestContext<UnitMode>) {
    rejected(&ctx, values().into_iter().map(case::div_mod_128_64_by_zero));
}

#[simplex::unit]
fn div_mod_128_64_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            non_zero_words().flat_map(move |b| {
                let (quotient, remainder) = (a / u128::from(b), (a % u128::from(b)) as u64);

                [
                    case::div_mod_128_64(a, b, (quotient ^ 1, remainder)),
                    case::div_mod_128_64(a, b, (quotient, remainder ^ 1)),
                ]
            })
        }),
    );
}

// 10. div_mod_128

const DIV_MOD_BRANCHES: [(u128, u128); 16] = [
    // a < b
    (0, 1),
    (5, u128::MAX),
    (1 << 64, (1 << 64) | u64::MAX as u128),
    // both fit in a word
    (u64::MAX as u128, 1),
    (u64::MAX as u128, 3),
    (7, 7),
    // equal high words, a >= b
    ((5 << 64) | u64::MAX as u128, 5 << 64),
    (u128::MAX, u128::MAX - 1),
    // b fits in a word, a does not
    (u128::MAX, 1),
    (u128::MAX, 3),
    (u128::MAX, u64::MAX as u128),
    (1 << 64, 2),
    // both wide: Algorithm D
    (u128::MAX, 1 << 64),
    (u128::MAX, (1 << 64) | u64::MAX as u128),
    ((u64::MAX as u128) << 64, ((NORMALIZED as u128) << 64) | 1),
    (u128::MAX, (3 << 64) | 5),
];

#[simplex::unit]
fn div_mod_128_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs()
            .filter(|&(_, b)| b != 0)
            .chain(DIV_MOD_BRANCHES)
            .map(|(a, b)| case::div_mod_128_reference(a, b)),
    );
}

#[simplex::unit]
fn div_mod_128_rejects_div_by_zero(ctx: TestContext<UnitMode>) {
    rejected(&ctx, values().into_iter().map(case::div_mod_128_by_zero));
}

#[simplex::unit]
fn div_mod_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        DIV_MOD_BRANCHES.into_iter().flat_map(|(a, b)| {
            [
                case::div_mod_128(a, b, ((a / b) ^ 1, a % b)),
                case::div_mod_128(a, b, (a / b, (a % b) ^ 1)),
            ]
        }),
    );
}

// Every arm `unwrap`s `expected`.
#[simplex::unit]
fn rejects_missing_expected(ctx: TestContext<UnitMode>) {
    let cases = [
        case::add_128_carry_reference(1, 2),
        case::add_128_64_carry_reference(1, 2),
        case::full_add_128_reference(CARRY, 1, 2),
        case::sub_128_borrow_reference(2, 1),
        case::full_sub_128_reference(BORROW, 2, 1),
        case::mul_128_wide_reference(2, 3),
        case::mul_128_64_wide_reference(2, 3),
        case::calculate_normalizer_base_64_reference(3, false),
        case::estimate_quotient_digit_base_64_reference((0, 0, 7), (NORMALIZED, 0)),
        case::div_mod_128_64_reference(7, 2),
        case::div_mod_128_reference(7, 2),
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
