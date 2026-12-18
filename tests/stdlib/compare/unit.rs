use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::common::case::DispatchCase;
use crate::common::confidential::{confidential_amount1, explicit_amount1};
use crate::common::unit::{first_byte_differs, last_byte_differs};
use crate::compare::case;

// 0. eq_confidential1

#[simplex::unit]
fn eq_confidential1_equal(ctx: TestContext<UnitMode>) {
    case::eq_confidential1((0, [0; 32]), (0, [0; 32]), true).accepts(&ctx);
    case::eq_confidential1((0, [0xA5; 32]), (0, [0xA5; 32]), true).accepts(&ctx);
    case::eq_confidential1((1, [u8::MAX; 32]), (1, [u8::MAX; 32]), true).accepts(&ctx);

    case::eq_confidential1((0, [0; 32]), (0, [0; 32]), false).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn eq_confidential1_distinct(ctx: TestContext<UnitMode>) {
    case::eq_confidential1((0, [0; 32]), (1, [0; 32]), false).accepts(&ctx);
    case::eq_confidential1((0, [0; 32]), (0, first_byte_differs(1)), false).accepts(&ctx);
    case::eq_confidential1((1, [0; 32]), (1, last_byte_differs(1)), false).accepts(&ctx);
    case::eq_confidential1((0, [0xA5; 32]), (1, [0xA6; 32]), false).accepts(&ctx);

    case::eq_confidential1((0, [0; 32]), (1, [0; 32]), true).rejects(&ctx, Rejection::Assertion);
}

// 1. eq_amount1

#[simplex::unit]
fn eq_amount1_equal(ctx: TestContext<UnitMode>) {
    // confidential
    case::eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
        true,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((1, [0xA5; 32])),
        confidential_amount1((1, [0xA5; 32])),
        true,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((1, [u8::MAX; 32])),
        confidential_amount1((1, [u8::MAX; 32])),
        true,
    )
    .accepts(&ctx);

    case::eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
        false,
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::eq_amount1(explicit_amount1(0), explicit_amount1(0), true).accepts(&ctx);
    case::eq_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts(&ctx);
    case::eq_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX), true).accepts(&ctx);

    case::eq_amount1(explicit_amount1(0), explicit_amount1(0), false)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn eq_amount1_distinct(ctx: TestContext<UnitMode>) {
    // confidential
    case::eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
        false,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, first_byte_differs(1))),
        false,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((1, [0; 32])),
        confidential_amount1((1, last_byte_differs(1))),
        false,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((0, [0xA5; 32])),
        confidential_amount1((1, [0xA6; 32])),
        false,
    )
    .accepts(&ctx);

    case::eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::eq_amount1(explicit_amount1(0), explicit_amount1(1), false).accepts(&ctx);
    case::eq_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts(&ctx);
    case::eq_amount1(
        explicit_amount1(u64::MAX),
        explicit_amount1(u64::MAX >> 1),
        false,
    )
    .accepts(&ctx);

    case::eq_amount1(explicit_amount1(0), explicit_amount1(1), true)
        .rejects(&ctx, Rejection::Assertion);

    // mixed
    case::eq_amount1(
        explicit_amount1(0),
        confidential_amount1((0, [0; 32])),
        false,
    )
    .accepts(&ctx);
    case::eq_amount1(
        confidential_amount1((1, [1; 32])),
        explicit_amount1(1),
        false,
    )
    .accepts(&ctx);

    case::eq_amount1(
        explicit_amount1(0),
        confidential_amount1((0, [0; 32])),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);
    case::eq_amount1(
        confidential_amount1((1, [1; 32])),
        explicit_amount1(1),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);
}

// 2. eq_token_amount1

#[simplex::unit]
fn eq_token_amount1_equal(ctx: TestContext<UnitMode>) {
    // confidential
    case::eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
        true,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((1, [0xA5; 32])),
        confidential_amount1((1, [0xA5; 32])),
        true,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((1, [u8::MAX; 32])),
        confidential_amount1((1, [u8::MAX; 32])),
        true,
    )
    .accepts(&ctx);

    case::eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
        false,
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::eq_token_amount1(explicit_amount1(0), explicit_amount1(0), true).accepts(&ctx);
    case::eq_token_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts(&ctx);
    case::eq_token_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX), true)
        .accepts(&ctx);

    case::eq_token_amount1(explicit_amount1(0), explicit_amount1(0), false)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn eq_token_amount1_distinct(ctx: TestContext<UnitMode>) {
    // confidential
    case::eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
        false,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, first_byte_differs(1))),
        false,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((1, [0; 32])),
        confidential_amount1((1, last_byte_differs(1))),
        false,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((0, [0xA5; 32])),
        confidential_amount1((1, [0xA6; 32])),
        false,
    )
    .accepts(&ctx);

    case::eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::eq_token_amount1(explicit_amount1(0), explicit_amount1(1), false).accepts(&ctx);
    case::eq_token_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        explicit_amount1(u64::MAX),
        explicit_amount1(u64::MAX >> 1),
        false,
    )
    .accepts(&ctx);

    case::eq_token_amount1(explicit_amount1(0), explicit_amount1(1), true)
        .rejects(&ctx, Rejection::Assertion);

    // mixed
    case::eq_token_amount1(
        explicit_amount1(0),
        confidential_amount1((0, [0; 32])),
        false,
    )
    .accepts(&ctx);
    case::eq_token_amount1(
        confidential_amount1((1, [1; 32])),
        explicit_amount1(1),
        false,
    )
    .accepts(&ctx);

    case::eq_token_amount1(
        explicit_amount1(0),
        confidential_amount1((0, [0; 32])),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);
    case::eq_token_amount1(
        confidential_amount1((1, [1; 32])),
        explicit_amount1(1),
        true,
    )
    .rejects(&ctx, Rejection::Assertion);
}
