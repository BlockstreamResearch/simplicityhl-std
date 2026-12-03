use simplex::either::Either;

use crate::common::case::DispatchCase;
use crate::common::numerics::U256;
use crate::compare::case;

// 0. eq_confidential1
#[test]
fn eq_confidential1_equal() {
    case::eq_confidential1((0, [0; 32]), (0, [0; 32]), true).accepts();
    case::eq_confidential1((0, [0xA5; 32]), (0, [0xA5; 32]), true).accepts();
    case::eq_confidential1((1, [u8::MAX; 32]), (1, [u8::MAX; 32]), true).accepts();
}

#[test]
fn eq_confidential1_distinct() {
    let mut first_byte_differs: U256 = [0; 32];
    first_byte_differs[0] = 1;

    let mut last_byte_differs: U256 = [0; 32];
    last_byte_differs[31] = 1;

    case::eq_confidential1((0, [0; 32]), (1, [0; 32]), false).accepts();
    case::eq_confidential1((0, [0; 32]), (0, first_byte_differs), false).accepts();
    case::eq_confidential1((1, [0; 32]), (1, last_byte_differs), false).accepts();
    case::eq_confidential1((0, [0xA5; 32]), (1, [0xA6; 32]), false).accepts();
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

    // explicit
    case::eq_amount1(simplex::either::Right(0), simplex::either::Right(0), true).accepts();
    case::eq_amount1(
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts();
    case::eq_amount1(
        simplex::either::Right(u64::MAX),
        simplex::either::Right(u64::MAX),
        true,
    )
    .accepts();
}

#[test]
fn eq_amount1_distinct() {
    // confidential
    let mut first_byte_differs: U256 = [0; 32];
    first_byte_differs[0] = 1;

    let mut last_byte_differs: U256 = [0; 32];
    last_byte_differs[31] = 1;

    case::eq_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((1, [0; 32])),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, first_byte_differs)),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((1, [0; 32])),
        Either::Left((1, last_byte_differs)),
        false,
    )
    .accepts();
    case::eq_amount1(
        Either::Left((0, [0xA5; 32])),
        Either::Left((1, [0xA6; 32])),
        false,
    )
    .accepts();

    // explicit
    case::eq_amount1(simplex::either::Right(0), simplex::either::Right(1), false).accepts();
    case::eq_amount1(
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts();
    case::eq_amount1(
        simplex::either::Right(u64::MAX),
        simplex::either::Right(u64::MAX >> 1),
        false,
    )
    .accepts();
}

// 1. eq_token_amount1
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

    // explicit
    case::eq_token_amount1(simplex::either::Right(0), simplex::either::Right(0), true).accepts();
    case::eq_token_amount1(
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        true,
    )
    .accepts();
    case::eq_token_amount1(
        simplex::either::Right(u64::MAX),
        simplex::either::Right(u64::MAX),
        true,
    )
    .accepts();
}

#[test]
fn eq_token_amount1_distinct() {
    // confidential
    let mut first_byte_differs: U256 = [0; 32];
    first_byte_differs[0] = 1;

    let mut last_byte_differs: U256 = [0; 32];
    last_byte_differs[31] = 1;

    case::eq_token_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((1, [0; 32])),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((0, [0; 32])),
        Either::Left((0, first_byte_differs)),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((1, [0; 32])),
        Either::Left((1, last_byte_differs)),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        Either::Left((0, [0xA5; 32])),
        Either::Left((1, [0xA6; 32])),
        false,
    )
    .accepts();

    // explicit
    case::eq_token_amount1(simplex::either::Right(0), simplex::either::Right(1), false).accepts();
    case::eq_token_amount1(
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A5),
        simplex::either::Right(0xA5A5_A5A5_A5A5_A5A6),
        false,
    )
    .accepts();
    case::eq_token_amount1(
        simplex::either::Right(u64::MAX),
        simplex::either::Right(u64::MAX >> 1),
        false,
    )
    .accepts();
}
