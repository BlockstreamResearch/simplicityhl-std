use simplex::either::Either;

use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;
use crate::common::numerics::U256;
use crate::compare::case;

fn first_byte_differs(value: u8) -> U256 {
    let mut v = [0; 32];
    v[0] = value;
    v
}
fn last_byte_differs(value: u8) -> U256 {
    let mut v = [0; 32];
    v[31] = value;
    v
}

// 0. eq_confidential1
#[test]
fn eq_confidential1_equal() {
    case::eq_confidential1((0, [0; 32]), (0, [0; 32]), true).accepts();
    case::eq_confidential1((0, [0xA5; 32]), (0, [0xA5; 32]), true).accepts();
    case::eq_confidential1((1, [u8::MAX; 32]), (1, [u8::MAX; 32]), true).accepts();

    case::eq_confidential1((0, [0; 32]), (0, [0; 32]), false).rejects(AssertFailed);
}

#[test]
fn eq_confidential1_distinct() {
    case::eq_confidential1((0, [0; 32]), (1, [0; 32]), false).accepts();
    case::eq_confidential1((0, [0; 32]), (0, first_byte_differs(1)), false).accepts();
    case::eq_confidential1((1, [0; 32]), (1, last_byte_differs(1)), false).accepts();
    case::eq_confidential1((0, [0xA5; 32]), (1, [0xA6; 32]), false).accepts();

    case::eq_confidential1((0, [0; 32]), (1, [0; 32]), true).rejects(AssertFailed);
}

// 1. eq_amount1
#[test]
fn eq_amount1_equal() {
    // confidential
    case::eq_amount1(Either::Left((0, [0; 32])), Either::Left((0, [0; 32])), true).accepts();
    case::eq_amount1(
        Either::Left((1, [0xA5; 32])),
        Either::Left((1, [0xA5; 32])),
        true,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((1, [u8::MAX; 32])),
        Either::Left((1, [u8::MAX; 32])),
        true,
    )
    .accepts();

    case::eq_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, [0; 32])),
        false,
    )
    .rejects(AssertFailed);

    // explicit
    case::eq_amount1(Either::Right(0), Either::Right(0), true).accepts();
    case::eq_amount1(
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts();
    case::eq_amount1(Either::Right(u64::MAX), Either::Right(u64::MAX), true).accepts();

    case::eq_amount1(Either::Right(0), Either::Right(0), false).rejects(AssertFailed);
}

#[test]
fn eq_amount1_distinct() {
    // confidential
    case::eq_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((1, [0; 32])),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, first_byte_differs(1))),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((1, [0; 32])),
        Either::Left((1, last_byte_differs(1))),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((0, [0xA5; 32])),
        Either::Left((1, [0xA6; 32])),
        false,
    )
    .accepts();

    case::eq_amount1(Either::Left((0, [0; 32])), Either::Left((1, [0; 32])), true)
        .rejects(AssertFailed);

    // explicit
    case::eq_amount1(Either::Right(0), Either::Right(1), false).accepts();
    case::eq_amount1(
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        Either::Right(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts();
    case::eq_amount1(Either::Right(u64::MAX), Either::Right(u64::MAX >> 1), false).accepts();

    case::eq_amount1(Either::Right(0), Either::Right(1), true).rejects(AssertFailed);

    // mixed
    case::eq_amount1(Either::Right(0), Either::Left((0, [0; 32])), false).accepts();
    case::eq_amount1(Either::Left((1, [1; 32])), Either::Right(1), false).accepts();

    case::eq_amount1(Either::Right(0), Either::Left((0, [0; 32])), true).rejects(AssertFailed);
    case::eq_amount1(Either::Left((1, [1; 32])), Either::Right(1), true).rejects(AssertFailed);
}

// 2. eq_token_amount1
#[test]
fn eq_token_amount1_equal() {
    // confidential
    case::eq_token_amount1(Either::Left((0, [0; 32])), Either::Left((0, [0; 32])), true).accepts();
    case::eq_token_amount1(
        Either::Left((1, [0xA5; 32])),
        Either::Left((1, [0xA5; 32])),
        true,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((1, [u8::MAX; 32])),
        Either::Left((1, [u8::MAX; 32])),
        true,
    )
    .accepts();

    case::eq_token_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, [0; 32])),
        false,
    )
    .rejects(AssertFailed);

    // explicit
    case::eq_token_amount1(Either::Right(0), Either::Right(0), true).accepts();
    case::eq_token_amount1(
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts();
    case::eq_token_amount1(Either::Right(u64::MAX), Either::Right(u64::MAX), true).accepts();

    case::eq_token_amount1(Either::Right(0), Either::Right(0), false).rejects(AssertFailed);
}

#[test]
fn eq_token_amount1_distinct() {
    // confidential
    case::eq_token_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((1, [0; 32])),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, first_byte_differs(1))),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((1, [0; 32])),
        Either::Left((1, last_byte_differs(1))),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((0, [0xA5; 32])),
        Either::Left((1, [0xA6; 32])),
        false,
    )
    .accepts();

    case::eq_token_amount1(Either::Left((0, [0; 32])), Either::Left((1, [0; 32])), true)
        .rejects(AssertFailed);

    // explicit
    case::eq_token_amount1(Either::Right(0), Either::Right(1), false).accepts();
    case::eq_token_amount1(
        Either::Right(0xA5A5_A5A5_A5A5_A5A5),
        Either::Right(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts();
    case::eq_token_amount1(Either::Right(u64::MAX), Either::Right(u64::MAX >> 1), false).accepts();

    case::eq_token_amount1(Either::Right(0), Either::Right(1), true).rejects(AssertFailed);

    // mixed
    case::eq_token_amount1(Either::Right(0), Either::Left((0, [0; 32])), false).accepts();
    case::eq_token_amount1(Either::Left((1, [1; 32])), Either::Right(1), false).accepts();

    case::eq_token_amount1(Either::Right(0), Either::Left((0, [0; 32])), true)
        .rejects(AssertFailed);
    case::eq_token_amount1(Either::Left((1, [1; 32])), Either::Right(1), true)
        .rejects(AssertFailed);
}
