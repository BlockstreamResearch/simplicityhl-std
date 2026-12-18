use primitive_types::U256;

use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::common::case::DispatchCase;
use crate::u256::support::{POW_255, halves, join, pairs, values, words};
use crate::uint::check::{accepted, check_all, rejected};
use crate::uint::wrong::{wrong_flagged, wrong_wide};

use super::case::{
    self, BORROW, NO_BORROW, Wide640, mul_512_128_reference, mul_wide, sub_reference,
};

fn wrong_640((top, middle, low): Wide640) -> [Wide640; 6] {
    [
        (top ^ 1, middle, low),
        (top ^ (1 << 127), middle, low),
        (top, middle ^ U256::one(), low),
        (top, middle ^ POW_255, low),
        (top, middle, low ^ U256::one()),
        (top, middle, low ^ POW_255),
    ]
}

// 0. sub_256_borrow

#[simplex::unit]
fn sub_256_borrow_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::sub_256_borrow_reference(a, b)),
    );
}

#[simplex::unit]
fn sub_256_borrow_half_boundaries(ctx: TestContext<UnitMode>) {
    // Equal low halves: no borrow from the low half into the high one.
    case::sub_256_borrow(join(7, 9), join(3, 9), (NO_BORROW, join(4, 0))).accepts(&ctx);

    // Low halves that differ by a whole half.
    case::sub_256_borrow(
        join(3, u128::MAX),
        join(7, 0),
        (BORROW, join(u128::MAX - 3, u128::MAX)),
    )
    .accepts(&ctx);

    case::sub_256_borrow(U256::MAX, U256::zero(), (NO_BORROW, U256::MAX)).accepts(&ctx);
    case::sub_256_borrow(U256::zero(), U256::MAX, (BORROW, U256::one())).accepts(&ctx);
}

#[simplex::unit]
fn sub_256_borrow_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_flagged(sub_reference(a, b)).map(|wrong| case::sub_256_borrow(a, b, wrong))
        }),
    );
}

// 1. mul_256_wide

#[simplex::unit]
fn mul_256_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().map(|(a, b)| case::mul_256_wide_reference(a, b)),
    );
}

#[simplex::unit]
fn mul_256_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|(a, b)| {
            wrong_wide(mul_wide(a, b), 256).map(|wrong| case::mul_256_wide(a, b, wrong))
        }),
    );
}

// 2. mul_256_64_wide

#[simplex::unit]
fn mul_256_64_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            words()
                .into_iter()
                .map(move |b| case::mul_256_64_wide_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn mul_256_64_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            words().into_iter().flat_map(move |b| {
                wrong_wide(mul_wide(a, U256::from(b)), 64)
                    .map(|wrong| case::mul_256_64_wide(a, b, wrong))
            })
        }),
    );
}

// 3. mul_256_128_wide

#[simplex::unit]
fn mul_256_128_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        values().into_iter().flat_map(|a| {
            halves()
                .into_iter()
                .map(move |b| case::mul_256_128_wide_reference(a, b))
        }),
    );
}

#[simplex::unit]
fn mul_256_128_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        values().into_iter().flat_map(|a| {
            halves().into_iter().flat_map(move |b| {
                wrong_wide(mul_wide(a, U256::from(b)), 128)
                    .map(|wrong| case::mul_256_128_wide(a, b, wrong))
            })
        }),
    );
}

// 4. mul_512_128_wide

#[simplex::unit]
fn mul_512_128_wide_matches_reference(ctx: TestContext<UnitMode>) {
    accepted(
        &ctx,
        pairs().flat_map(|a| {
            halves()
                .into_iter()
                .map(move |c| case::mul_512_128_wide_reference(a, c))
        }),
    );
}

#[simplex::unit]
fn mul_512_128_wide_carries_into_top(ctx: TestContext<UnitMode>) {
    // (2^512 - 1) * (2^128 - 1) = 2^640 - 2^512 - 2^128 + 1.
    let expected = (
        u128::MAX - 1,
        U256::MAX,
        U256::MAX - U256::from(u128::MAX) + 1,
    );

    case::mul_512_128_wide((U256::MAX, U256::MAX), u128::MAX, expected).accepts(&ctx);
}

#[simplex::unit]
fn mul_512_128_wide_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        pairs().flat_map(|a| {
            [1, u128::MAX].into_iter().flat_map(move |c| {
                wrong_640(mul_512_128_reference(a, c))
                    .map(|wrong| case::mul_512_128_wide(a, c, wrong))
            })
        }),
    );
}

// 5. mul_256_128

#[simplex::unit]
fn mul_256_128_matches_reference(ctx: TestContext<UnitMode>) {
    let fitting = values().into_iter().flat_map(|a| {
        halves()
            .into_iter()
            .filter(move |&b| mul_wide(a, U256::from(b)).0.is_zero())
            .map(move |b| case::mul_256_128_reference(a, b))
    });

    accepted(&ctx, fitting);
}

#[simplex::unit]
fn mul_256_128_largest_product(ctx: TestContext<UnitMode>) {
    // (2^128 + 1) * (2^128 - 1) = 2^256 - 1.
    case::mul_256_128(join(1, 1), u128::MAX, U256::MAX).accepts(&ctx);
}

#[simplex::unit]
fn mul_256_128_rejects_overflow(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        [
            case::mul_256_128_unguarded(U256::MAX, 2),
            case::mul_256_128_unguarded(join(2, 0), u128::MAX),
            case::mul_256_128_unguarded(join(1, 2), u128::MAX),
        ],
    );
}

#[simplex::unit]
fn mul_256_128_rejects_wrong_result(ctx: TestContext<UnitMode>) {
    rejected(
        &ctx,
        [
            case::mul_256_128(U256::from(6), 7, U256::from(43)),
            case::mul_256_128(join(1, 1), u128::MAX, U256::MAX ^ POW_255),
        ],
    );
}

// Every arm `unwrap`s `expected`.
#[simplex::unit]
fn rejects_missing_expected(ctx: TestContext<UnitMode>) {
    let (two, three) = (U256::from(2), U256::from(3));

    let cases = [
        case::sub_256_borrow_reference(three, two),
        case::mul_256_wide_reference(two, three),
        case::mul_256_64_wide_reference(two, 3),
        case::mul_256_128_wide_reference(two, 3),
        case::mul_512_128_wide_reference((two, three), 3),
        case::mul_256_128_reference(two, 3),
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
