use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::asserts::case;
use crate::common::case::DispatchCase;
use crate::common::confidential::{confidential_amount1, explicit_amount1};
use crate::common::numerics::U256;
use crate::common::unit::{first_byte_differs, last_byte_differs};

// 0. assert_eq_1

#[simplex::unit]
fn assert_eq_1_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_1(0, 0).accepts(&ctx);
    case::assert_eq_1(1, 1).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_1_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_1(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_1(1, 0).rejects(&ctx, Rejection::Assertion);
}

// 1. assert_eq_8

#[simplex::unit]
fn assert_eq_8_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_8(0, 0).accepts(&ctx);
    case::assert_eq_8(0xA5, 0xA5).accepts(&ctx);
    case::assert_eq_8(u8::MAX, u8::MAX).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_8_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_8(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_8(u8::MAX, 0).rejects(&ctx, Rejection::Assertion);
}

// 2. assert_eq_16

#[simplex::unit]
fn assert_eq_16_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_16(0, 0).accepts(&ctx);
    case::assert_eq_16(0xA5A5, 0xA5A5).accepts(&ctx);
    case::assert_eq_16(u16::MAX, u16::MAX).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_16_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_16(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_16(0x00FF, 0x01FF).rejects(&ctx, Rejection::Assertion);
}

// 3. assert_eq_32

#[simplex::unit]
fn assert_eq_32_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_32(0, 0).accepts(&ctx);
    case::assert_eq_32(0xA5A5_A5A5, 0xA5A5_A5A5).accepts(&ctx);
    case::assert_eq_32(u32::MAX, u32::MAX).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_32_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_32(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_32(u32::MAX, u32::MAX >> 1).rejects(&ctx, Rejection::Assertion);
}

// 4. assert_eq_64

#[simplex::unit]
fn assert_eq_64_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_64(0, 0).accepts(&ctx);
    case::assert_eq_64(0xA5A5_A5A5_A5A5_A5A5, 0xA5A5_A5A5_A5A5_A5A5).accepts(&ctx);
    case::assert_eq_64(u64::MAX, u64::MAX).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_64_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_64(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_64(u64::MAX, u64::MAX >> 1).rejects(&ctx, Rejection::Assertion);
}

// 5. assert_eq_128

#[simplex::unit]
fn assert_eq_128_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_128(0, 0).accepts(&ctx);
    case::assert_eq_128(
        0xA5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5,
        0xA5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5_A5A5,
    )
    .accepts(&ctx);
    case::assert_eq_128(u128::MAX, u128::MAX).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_128_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_128(0, 1).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_128(u128::from(u64::MAX), u128::MAX).rejects(&ctx, Rejection::Assertion);
}

// 6. assert_eq_256

#[simplex::unit]
fn assert_eq_256_accepts_equal(ctx: TestContext<UnitMode>) {
    let value: U256 = [0xA5; 32];

    case::assert_eq_256([0; 32], [0; 32]).accepts(&ctx);
    case::assert_eq_256(value, value).accepts(&ctx);
    case::assert_eq_256([u8::MAX; 32], [u8::MAX; 32]).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_256_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_256([0; 32], first_byte_differs(1)).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_256([0; 32], last_byte_differs(1)).rejects(&ctx, Rejection::Assertion);
}

// 7. assert_eq_bool

#[simplex::unit]
fn assert_eq_bool_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_bool(false, false).accepts(&ctx);
    case::assert_eq_bool(true, true).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_bool_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_bool(false, true).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_bool(true, false).rejects(&ctx, Rejection::Assertion);
}

// 8. assert_eq_confidential1

#[simplex::unit]
fn assert_eq_confidential1_accepts_equal(ctx: TestContext<UnitMode>) {
    case::assert_eq_confidential1((0, [0; 32]), (0, [0; 32])).accepts(&ctx);
    case::assert_eq_confidential1((0, [0xA5; 32]), (0, [0xA5; 32])).accepts(&ctx);
    case::assert_eq_confidential1((1, [u8::MAX; 32]), (1, [u8::MAX; 32])).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_confidential1_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::assert_eq_confidential1((0, [0; 32]), (1, [0; 32])).rejects(&ctx, Rejection::Assertion);
    case::assert_eq_confidential1((0, [0; 32]), (0, first_byte_differs(1)))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_confidential1((1, [0; 32]), (1, last_byte_differs(1)))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_confidential1((0, [0xA5; 32]), (1, [0xA6; 32]))
        .rejects(&ctx, Rejection::Assertion);
}

// 9. assert_eq_amount1

#[simplex::unit]
fn assert_eq_amount1_accepts_equal(ctx: TestContext<UnitMode>) {
    // confidential
    case::assert_eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
    )
    .accepts(&ctx);
    case::assert_eq_amount1(
        confidential_amount1((1, [0xA5; 32])),
        confidential_amount1((1, [0xA5; 32])),
    )
    .accepts(&ctx);
    case::assert_eq_amount1(
        confidential_amount1((1, [u8::MAX; 32])),
        confidential_amount1((1, [u8::MAX; 32])),
    )
    .accepts(&ctx);

    // explicit
    case::assert_eq_amount1(explicit_amount1(0), explicit_amount1(0)).accepts(&ctx);
    case::assert_eq_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
    )
    .accepts(&ctx);
    case::assert_eq_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX)).accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_amount1_rejects_distinct(ctx: TestContext<UnitMode>) {
    // confidential
    case::assert_eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, first_byte_differs(1))),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(
        confidential_amount1((1, [0; 32])),
        confidential_amount1((1, last_byte_differs(1))),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(
        confidential_amount1((0, [0xA5; 32])),
        confidential_amount1((1, [0xA6; 32])),
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::assert_eq_amount1(explicit_amount1(0), explicit_amount1(1))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A6),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX >> 1))
        .rejects(&ctx, Rejection::Assertion);

    // mixed
    case::assert_eq_amount1(explicit_amount1(0), confidential_amount1((0, [0; 32])))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_amount1(confidential_amount1((1, [1; 32])), explicit_amount1(1))
        .rejects(&ctx, Rejection::Assertion);
}

// 10. assert_eq_token_amount1

#[simplex::unit]
fn assert_eq_token_amount1_accepts_equal(ctx: TestContext<UnitMode>) {
    // confidential
    case::assert_eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, [0; 32])),
    )
    .accepts(&ctx);
    case::assert_eq_token_amount1(
        confidential_amount1((1, [0xA5; 32])),
        confidential_amount1((1, [0xA5; 32])),
    )
    .accepts(&ctx);
    case::assert_eq_token_amount1(
        confidential_amount1((1, [u8::MAX; 32])),
        confidential_amount1((1, [u8::MAX; 32])),
    )
    .accepts(&ctx);

    // explicit
    case::assert_eq_token_amount1(explicit_amount1(0), explicit_amount1(0)).accepts(&ctx);
    case::assert_eq_token_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
    )
    .accepts(&ctx);
    case::assert_eq_token_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX))
        .accepts(&ctx);
}

#[simplex::unit]
fn assert_eq_token_amount1_rejects_distinct(ctx: TestContext<UnitMode>) {
    // confidential
    case::assert_eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((1, [0; 32])),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(
        confidential_amount1((0, [0; 32])),
        confidential_amount1((0, first_byte_differs(1))),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(
        confidential_amount1((1, [0; 32])),
        confidential_amount1((1, last_byte_differs(1))),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(
        confidential_amount1((0, [0xA5; 32])),
        confidential_amount1((1, [0xA6; 32])),
    )
    .rejects(&ctx, Rejection::Assertion);

    // explicit
    case::assert_eq_token_amount1(explicit_amount1(0), explicit_amount1(1))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A5),
        explicit_amount1(0xA5A5_A5A5_A5A5_A5A6),
    )
    .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(explicit_amount1(u64::MAX), explicit_amount1(u64::MAX >> 1))
        .rejects(&ctx, Rejection::Assertion);

    // mixed
    case::assert_eq_token_amount1(explicit_amount1(0), confidential_amount1((0, [0; 32])))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_eq_token_amount1(confidential_amount1((1, [1; 32])), explicit_amount1(1))
        .rejects(&ctx, Rejection::Assertion);
}

// 11. assert_none_1

#[simplex::unit]
fn assert_none_1_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_1(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_1_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_1(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_1(Some(1)).rejects(&ctx, Rejection::Assertion);
}

// 12. assert_none_8

#[simplex::unit]
fn assert_none_8_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_8(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_8_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_8(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_8(Some(u8::MAX)).rejects(&ctx, Rejection::Assertion);
}

// 13. assert_none_16

#[simplex::unit]
fn assert_none_16_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_16(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_16_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_16(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_16(Some(u16::MAX)).rejects(&ctx, Rejection::Assertion);
}

// 14. assert_none_32

#[simplex::unit]
fn assert_none_32_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_32(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_32_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_32(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_32(Some(u32::MAX)).rejects(&ctx, Rejection::Assertion);
}

// 15. assert_none_64

#[simplex::unit]
fn assert_none_64_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_64(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_64_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_64(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_64(Some(u64::MAX)).rejects(&ctx, Rejection::Assertion);
}

// 16. assert_none_128

#[simplex::unit]
fn assert_none_128_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_128(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_128_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_128(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_128(Some(u128::MAX)).rejects(&ctx, Rejection::Assertion);
}

// 17. assert_none_256

#[simplex::unit]
fn assert_none_256_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_256(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_256_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_256(Some([0; 32])).rejects(&ctx, Rejection::Assertion);
    case::assert_none_256(Some([u8::MAX; 32])).rejects(&ctx, Rejection::Assertion);
}

// 18. assert_none_bool

#[simplex::unit]
fn assert_none_bool_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_bool(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_bool_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_bool(Some(0)).rejects(&ctx, Rejection::Assertion);
    case::assert_none_bool(Some(1)).rejects(&ctx, Rejection::Assertion);
}

// 19. assert_none_confidential1

#[simplex::unit]
fn assert_none_confidential1_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_confidential1(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_confidential1_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_confidential1(Some((0, [0; 32]))).rejects(&ctx, Rejection::Assertion);
    case::assert_none_confidential1(Some((0, [0xA5; 32]))).rejects(&ctx, Rejection::Assertion);
    case::assert_none_confidential1(Some((1, [u8::MAX; 32]))).rejects(&ctx, Rejection::Assertion);
}

// 20. assert_none_amount1

#[simplex::unit]
fn assert_none_amount1_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_amount1(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_amount1_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_amount1(Some(confidential_amount1((0, [0; 32]))))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_amount1(Some(confidential_amount1((1, [0xA5; 32]))))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_amount1(Some(confidential_amount1((1, [u8::MAX; 32]))))
        .rejects(&ctx, Rejection::Assertion);

    case::assert_none_amount1(Some(explicit_amount1(0))).rejects(&ctx, Rejection::Assertion);
    case::assert_none_amount1(Some(explicit_amount1(0xA5A5_A5A5_A5A5_A5A5)))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_amount1(Some(explicit_amount1(u64::MAX))).rejects(&ctx, Rejection::Assertion);
}

// 21. assert_none_token_amount1

#[simplex::unit]
fn assert_none_token_amount1_accepts_none(ctx: TestContext<UnitMode>) {
    case::assert_none_token_amount1(None).accepts(&ctx);
}

#[simplex::unit]
fn assert_none_token_amount1_rejects_some(ctx: TestContext<UnitMode>) {
    case::assert_none_token_amount1(Some(confidential_amount1((0, [0; 32]))))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_token_amount1(Some(confidential_amount1((1, [0xA5; 32]))))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_token_amount1(Some(confidential_amount1((1, [u8::MAX; 32]))))
        .rejects(&ctx, Rejection::Assertion);

    case::assert_none_token_amount1(Some(explicit_amount1(0))).rejects(&ctx, Rejection::Assertion);
    case::assert_none_token_amount1(Some(explicit_amount1(0xA5A5_A5A5_A5A5_A5A5)))
        .rejects(&ctx, Rejection::Assertion);
    case::assert_none_token_amount1(Some(explicit_amount1(u64::MAX)))
        .rejects(&ctx, Rejection::Assertion);
}
