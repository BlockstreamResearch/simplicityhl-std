use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::common::case::DispatchCase;
use crate::secp256k1::math::{
    Fe, Ge, Gej, INFINITY, ONE, SECP_N, SECP_P, Scalar, ZERO, add_u256, compress, g_times,
    ge_negate, ge_to_gej, rescale, u256, x_one,
};

use super::case;

// 0. ge_to_point

#[simplex::unit]
fn ge_to_point_matches_parity(ctx: TestContext<UnitMode>) {
    // G and -G have opposite y parity (p is odd), so both branches are covered.
    let g: Ge = g_times(1);

    case::ge_to_point_compresses(g).accepts(&ctx);
    case::ge_to_point_compresses(ge_negate(g)).accepts(&ctx);
}

// 1. point_to_gej

#[simplex::unit]
fn point_to_gej_roundtrip(ctx: TestContext<UnitMode>) {
    let g: Ge = g_times(1);

    case::point_to_gej_roundtrip(g).accepts(&ctx);
    case::point_to_gej_roundtrip(ge_negate(g)).accepts(&ctx);
}

#[simplex::unit]
fn point_to_gej_rejects_invalid_x(ctx: TestContext<UnitMode>) {
    // Off-curve x = 0: `decompress` returns `None`.
    case::point_to_gej((0, ZERO), (0, ZERO)).rejects(&ctx, Rejection::Unwrap);

    // Unreduced x = p ≡ 0: the same off-curve x.
    case::point_to_gej((0, SECP_P), (0, ZERO)).rejects(&ctx, Rejection::Unwrap);
}

#[simplex::unit]
fn point_to_gej_reduces_x(ctx: TestContext<UnitMode>) {
    let (parity, x) = compress(x_one());

    // `decompress` reads x mod p: (parity, 1 + p) decompresses to the point with x = 1.
    case::point_to_gej((parity, add_u256(x, SECP_P)), (parity, x)).accepts(&ctx);
}

// 2. fe_sub

#[simplex::unit]
fn fe_sub_self_is_zero(ctx: TestContext<UnitMode>) {
    let a: Fe = [0xEF; 32];

    case::fe_sub(a, a, ZERO).accepts(&ctx);
}

#[simplex::unit]
fn fe_sub_underflow_and_unreduced(ctx: TestContext<UnitMode>) {
    case::fe_sub_reference([0xFE; 32], ZERO).accepts(&ctx);
    case::fe_sub_reference([0xFF; 32], ZERO).accepts(&ctx);

    case::fe_sub_reference(ZERO, ONE).accepts(&ctx);
    case::fe_sub_reference(SECP_P, ONE).accepts(&ctx);
    case::fe_sub_reference(ONE, SECP_P).accepts(&ctx);
}

#[simplex::unit]
fn fe_sub_matches_reference(ctx: TestContext<UnitMode>) {
    let a: Fe = [0xFE; 32];
    let b: Fe = [0xEF; 32];

    case::fe_sub_reference(a, b).accepts(&ctx);
    case::fe_sub_reference(b, a).accepts(&ctx);
}

// 3. scalar_sub

#[simplex::unit]
fn scalar_sub_matches_reference(ctx: TestContext<UnitMode>) {
    let a: Scalar = [0xA5; 32];
    let b: Scalar = [0x5A; 32];

    case::scalar_sub_reference(a, b).accepts(&ctx);
    case::scalar_sub_reference(b, a).accepts(&ctx);
}

#[simplex::unit]
fn scalar_sub_self_is_zero(ctx: TestContext<UnitMode>) {
    let a: Scalar = [0xA5; 32];

    case::scalar_sub(a, a, ZERO).accepts(&ctx);
}

#[simplex::unit]
fn scalar_sub_underflow_and_unreduced(ctx: TestContext<UnitMode>) {
    case::scalar_sub_reference([0xFF; 32], ZERO).accepts(&ctx);
    case::scalar_sub_reference(ZERO, ONE).accepts(&ctx);
    case::scalar_sub_reference(SECP_N, ONE).accepts(&ctx);
    case::scalar_sub_reference(ONE, SECP_N).accepts(&ctx);
}

// 4. gej_sub

#[simplex::unit]
fn gej_sub_matches_reference(ctx: TestContext<UnitMode>) {
    let p: Ge = g_times(0x01);
    let q: Ge = g_times(0x10);

    case::gej_sub_reference(p, q).accepts(&ctx);
    case::gej_sub_reference(q, p).accepts(&ctx);
}

#[simplex::unit]
fn gej_sub_edge_cases(ctx: TestContext<UnitMode>) {
    let g: Ge = g_times(1);
    let two_g: Gej = ge_to_gej(g_times(2));

    // P - P = inf
    case::gej_sub_reference(g, g).accepts(&ctx);

    // G - (-G) = G + G = 2G
    case::gej_sub(ge_to_gej(g), ge_to_gej(ge_negate(g)), two_g).accepts(&ctx);

    // 3G - G = 2G, both operands with non-unit Z
    case::gej_sub(
        rescale(g_times(3), [0x4E; 32]),
        rescale(g, [0x2A; 32]),
        two_g,
    )
    .accepts(&ctx);
}

#[simplex::unit]
fn gej_sub_infinity_operands(ctx: TestContext<UnitMode>) {
    let g: Gej = ge_to_gej(g_times(1));
    let minus_g: Gej = ge_to_gej(ge_negate(g_times(1)));

    // G - inf = G
    case::gej_sub(g, INFINITY, g).accepts(&ctx);

    // inf - G = -G
    case::gej_sub(INFINITY, g, minus_g).accepts(&ctx);

    // inf - inf = inf
    case::gej_sub(INFINITY, INFINITY, INFINITY).accepts(&ctx);
}

// 5. fe_eq

#[simplex::unit]
fn fe_eq_reflexive(ctx: TestContext<UnitMode>) {
    let a: Fe = [0xFE; 32];

    case::fe_eq(a, a).accepts(&ctx);
}

#[simplex::unit]
fn fe_eq_zero_and_p_are_equal(ctx: TestContext<UnitMode>) {
    case::fe_eq(ZERO, SECP_P).accepts(&ctx);
}

#[simplex::unit]
fn fe_eq_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::fe_eq(ZERO, ONE).rejects(&ctx, Rejection::Assertion);
    // n ≢ 0 (mod p): catches reducing by the wrong modulus.
    case::fe_eq(ZERO, SECP_N).rejects(&ctx, Rejection::Assertion);
}

// 6. scalar_eq

#[simplex::unit]
fn scalar_eq_s_and_s_plus_n_are_equal(ctx: TestContext<UnitMode>) {
    let s: Scalar = u256(5);

    case::scalar_eq(s, add_u256(s, SECP_N)).accepts(&ctx);
}

#[simplex::unit]
fn scalar_eq_rejects_distinct(ctx: TestContext<UnitMode>) {
    case::scalar_eq(ZERO, ONE).rejects(&ctx, Rejection::Assertion);
    // p ≢ 0 (mod n): catches reducing by the wrong modulus.
    case::scalar_eq(ZERO, SECP_P).rejects(&ctx, Rejection::Assertion);
}

// 7. ge_eq

#[simplex::unit]
fn ge_eq_reflexive(ctx: TestContext<UnitMode>) {
    let g: Ge = g_times(1);

    case::ge_eq(g, g).accepts(&ctx);
}

#[simplex::unit]
fn ge_eq_reduces_coordinates(ctx: TestContext<UnitMode>) {
    let (x, y) = x_one();

    case::ge_eq((x, y), (add_u256(x, SECP_P), y)).accepts(&ctx);
}

#[simplex::unit]
fn ge_eq_rejects_negation(ctx: TestContext<UnitMode>) {
    case::ge_eq_negation(g_times(1)).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn ge_eq_rejects_different_x(ctx: TestContext<UnitMode>) {
    case::ge_eq(g_times(1), g_times(2)).rejects(&ctx, Rejection::Assertion);
}

// 8. gej_point_eq

#[simplex::unit]
fn gej_point_eq_rescaled(ctx: TestContext<UnitMode>) {
    case::gej_point_eq_rescaled(g_times(1), [0x4E; 32]).accepts(&ctx);
}

#[simplex::unit]
fn gej_point_eq_rejects_negation(ctx: TestContext<UnitMode>) {
    case::gej_point_eq_negation(g_times(1)).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn gej_point_eq_off_curve_is_false(ctx: TestContext<UnitMode>) {
    // x = 0 is off-curve: 7 is not a square mod p.
    case::gej_point_eq_off_curve_point(g_times(1), ZERO).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn gej_point_eq_rejects_off_curve_gej(ctx: TestContext<UnitMode>) {
    // (x, 1) shares x with G but is off-curve.
    case::gej_point_eq_off_curve_gej(g_times(1).0, ONE).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn gej_point_eq_rejects_infinity(ctx: TestContext<UnitMode>) {
    case::gej_point_eq(INFINITY, compress(g_times(1))).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn gej_point_eq_rejects_other_point(ctx: TestContext<UnitMode>) {
    case::gej_point_eq(ge_to_gej(g_times(1)), compress(g_times(2)))
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn gej_point_eq_reduces_x(ctx: TestContext<UnitMode>) {
    let (x, y) = x_one();
    let x_unreduced = add_u256(x, SECP_P);
    let (parity, _) = compress((x, y));

    // Reduced Gej, unreduced point.
    case::gej_point_eq(ge_to_gej((x, y)), (parity, x_unreduced)).accepts(&ctx);

    // Unreduced Gej, reduced point.
    case::gej_point_eq(ge_to_gej((x_unreduced, y)), (parity, x)).accepts(&ctx);
}

// 9. safe_gej_normalize

#[simplex::unit]
fn safe_gej_normalize_roundtrip(ctx: TestContext<UnitMode>) {
    let g: Ge = g_times(1);

    case::safe_gej_normalize_rescaled(g, ONE).accepts(&ctx);
    case::safe_gej_normalize_rescaled(g, [0x4E; 32]).accepts(&ctx);
}

#[simplex::unit]
fn safe_gej_normalize_rejects_infinity(ctx: TestContext<UnitMode>) {
    // `gej_normalize` returns `None` for infinity, so `unwrap` fails before the comparison.
    case::safe_gej_normalize(INFINITY, Ge::default()).rejects(&ctx, Rejection::Unwrap);
}
