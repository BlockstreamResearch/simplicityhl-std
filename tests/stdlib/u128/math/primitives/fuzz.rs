use simplex::fuzz::proptest::option;
use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::num::UintFuzz;

use super::case::{
    self, BORROW, CARRY, Flagged, NO_BORROW, NO_CARRY, NORMALIZED, Wide, add_reference, join,
    sub_reference,
};

/// A u128 with a non-zero high word.
fn arb_wide_u128() -> BoxedStrategy<u128> {
    u128::arb_range(1 << 64, u128::MAX)
}

/// Which part of a [`Flagged`] result to get wrong: a bit of the value, or the flag.
fn arb_flagged_error() -> impl Strategy<Value = Option<u32>> {
    option::of(0..u128::BITS)
}

fn wrong_flagged((flag, value): Flagged, error: Option<u32>) -> Flagged {
    match error {
        Some(bit) => (flag, value ^ (1 << bit)),
        None => (!flag, value),
    }
}

/// Which bit of a [`Wide`] result to flip: in the high half, and its position.
fn arb_wide_error() -> impl Strategy<Value = (bool, u32)> {
    (any::<bool>(), 0..u128::BITS)
}

fn wrong_wide((high, low): Wide, (in_high, bit): (bool, u32)) -> Wide {
    if in_high {
        (high ^ (1 << bit), low)
    } else {
        (high, low ^ (1 << bit))
    }
}

fn arb_equal_top_digits() -> impl Strategy<Value = ((u64, u64, u64), (u64, u64))> {
    (u64::arb_from(NORMALIZED), u64::arb_non_zero()).prop_flat_map(|(v1, v0)| {
        (0..v0, u64::arb_any()).prop_map(move |(u1, u0)| ((v1, u1, u0), (v1, v0)))
    })
}

/// A normalized divisor `(v1, v0)` and a dividend `(u2, u1, u0)` with `(u2, u1) < (v1, v0)`, so the
/// quotient is a digit.
fn arb_digit_inputs() -> impl Strategy<Value = ((u64, u64, u64), (u64, u64))> {
    let lower_top_digit = u64::arb_from(NORMALIZED).prop_flat_map(|v1| {
        (0..v1, u64::arb_any(), u64::arb_any(), u64::arb_any())
            .prop_map(move |(u2, u1, u0, v0)| ((u2, u1, u0), (v1, v0)))
    });

    prop_oneof![lower_top_digit, arb_equal_top_digits()]
}

// 0. add_128_carry

#[simplex::fuzz]
fn add_128_carry_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (u128::arb_any(), u128::arb_any()), |(a, b)| {
        case::add_128_carry_reference(a, b)
    });
}

/// `a = MAX`, so any non-zero `b` carries out.
#[simplex::fuzz]
fn add_128_carry_overflows(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_non_zero(), |b| {
        case::add_128_carry(u128::MAX, b, (CARRY, b - 1))
    });
}

#[simplex::fuzz]
fn add_128_carry_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u128::arb_any(), arb_flagged_error());

    rejects(&context, inputs, |(a, b, error)| {
        case::add_128_carry(a, b, wrong_flagged(add_reference(NO_CARRY, a, b), error))
    });
}

// 1. add_128_64_carry

#[simplex::fuzz]
fn add_128_64_carry_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (u128::arb_any(), u64::arb_any()), |(a, b)| {
        case::add_128_64_carry_reference(a, b)
    });
}

#[simplex::fuzz]
fn add_128_64_carry_overflows(context: TestContext<FuzzMode>) {
    accepts(&context, u64::arb_non_zero(), |b| {
        case::add_128_64_carry(u128::MAX, b, (CARRY, u128::from(b) - 1))
    });
}

#[simplex::fuzz]
fn add_128_64_carry_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u64::arb_any(), arb_flagged_error());

    rejects(&context, inputs, |(a, b, error)| {
        let expected = add_reference(NO_CARRY, a, u128::from(b));

        case::add_128_64_carry(a, b, wrong_flagged(expected, error))
    });
}

// 2. full_add_128

#[simplex::fuzz]
fn full_add_128_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (any::<bool>(), u128::arb_any(), u128::arb_any()),
        |(carry, a, b)| case::full_add_128_reference(carry, a, b),
    );
}

/// `a = MAX` and the input carry set: any `b` carries out.
#[simplex::fuzz]
fn full_add_128_overflows_with_carry(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_any(), |b| {
        case::full_add_128(CARRY, u128::MAX, b, (CARRY, b))
    });
}

#[simplex::fuzz]
fn full_add_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (
        any::<bool>(),
        u128::arb_any(),
        u128::arb_any(),
        arb_flagged_error(),
    );

    rejects(&context, inputs, |(carry, a, b, error)| {
        case::full_add_128(
            carry,
            a,
            b,
            wrong_flagged(add_reference(carry, a, b), error),
        )
    });
}

#[simplex::fuzz]
fn full_add_128_rejects_ignored_carry(context: TestContext<FuzzMode>) {
    rejects(&context, (u128::arb_any(), u128::arb_any()), |(a, b)| {
        case::full_add_128(CARRY, a, b, add_reference(NO_CARRY, a, b))
    });
}

// 3. sub_128_borrow

#[simplex::fuzz]
fn sub_128_borrow_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (u128::arb_any(), u128::arb_any()), |(a, b)| {
        case::sub_128_borrow_reference(a, b)
    });
}

#[simplex::fuzz]
fn sub_128_borrow_equal_operands(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_any(), |a| {
        case::sub_128_borrow(a, a, (NO_BORROW, 0))
    });
}

/// Equal low words, so the low word never borrows from the high one.
#[simplex::fuzz]
fn sub_128_borrow_equal_low_words(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_any(), u64::arb_any()),
        |(a, b_high)| case::sub_128_borrow_reference(a, join(b_high, a as u64)),
    );
}

/// `a_low = MAX` and `b_low = 0`: the low word differs by a whole word.
#[simplex::fuzz]
fn sub_128_borrow_max_low_difference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u64::arb_any(), u64::arb_any()),
        |(a_high, b_high)| case::sub_128_borrow_reference(join(a_high, u64::MAX), join(b_high, 0)),
    );
}

/// `b = MAX`, so any `a` below it borrows.
#[simplex::fuzz]
fn sub_128_borrow_underflows(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_range(0, u128::MAX - 1), |a| {
        case::sub_128_borrow(a, u128::MAX, (BORROW, a + 1))
    });
}

#[simplex::fuzz]
fn sub_128_borrow_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u128::arb_any(), arb_flagged_error());

    rejects(&context, inputs, |(a, b, error)| {
        case::sub_128_borrow(a, b, wrong_flagged(sub_reference(NO_BORROW, a, b), error))
    });
}

// 4. full_sub_128

#[simplex::fuzz]
fn full_sub_128_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (any::<bool>(), u128::arb_any(), u128::arb_any()),
        |(borrow, a, b)| case::full_sub_128_reference(borrow, a, b),
    );
}

/// `a = b` and the input borrow set: only the input borrow underflows.
#[simplex::fuzz]
fn full_sub_128_borrow_alone_underflows(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_any(), |a| {
        case::full_sub_128(BORROW, a, a, (BORROW, u128::MAX))
    });
}

/// `b = MAX` and the input borrow set: any `a` below it borrows.
#[simplex::fuzz]
fn full_sub_128_underflows_with_borrow(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_range(0, u128::MAX - 1), |a| {
        case::full_sub_128(BORROW, a, u128::MAX, (BORROW, a))
    });
}

#[simplex::fuzz]
fn full_sub_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (
        any::<bool>(),
        u128::arb_any(),
        u128::arb_any(),
        arb_flagged_error(),
    );

    rejects(&context, inputs, |(borrow, a, b, error)| {
        case::full_sub_128(
            borrow,
            a,
            b,
            wrong_flagged(sub_reference(borrow, a, b), error),
        )
    });
}

#[simplex::fuzz]
fn full_sub_128_rejects_ignored_borrow(context: TestContext<FuzzMode>) {
    rejects(&context, (u128::arb_any(), u128::arb_any()), |(a, b)| {
        case::full_sub_128(BORROW, a, b, sub_reference(NO_BORROW, a, b))
    });
}

// 5. mul_128_wide

#[simplex::fuzz]
fn mul_128_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (u128::arb_any(), u128::arb_any()), |(a, b)| {
        case::mul_128_wide_reference(a, b)
    });
}

#[simplex::fuzz]
fn mul_128_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u128::arb_any(), arb_wide_error());

    rejects(&context, inputs, |(a, b, error)| {
        case::mul_128_wide(a, b, wrong_wide(a.mul_wide(b), error))
    });
}

// 6. mul_128_64_wide

#[simplex::fuzz]
fn mul_128_64_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (u128::arb_any(), u64::arb_any()), |(a, b)| {
        case::mul_128_64_wide_reference(a, b)
    });
}

#[simplex::fuzz]
fn mul_128_64_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u64::arb_any(), arb_wide_error());

    rejects(&context, inputs, |(a, b, error)| {
        case::mul_128_64_wide(a, b, wrong_wide(a.mul_wide(u128::from(b)), error))
    });
}

// 7. calculate_normalizer_base_64

/// A low word below `2^63`, which is scaled up.
#[simplex::fuzz]
fn calculate_normalizer_base_64_small_low_word(context: TestContext<FuzzMode>) {
    accepts(&context, u64::arb_range(1, NORMALIZED - 1), |b| {
        case::calculate_normalizer_base_64_reference(u128::from(b), false)
    });
}

/// A low word that is already normalized, which the normalizer `1` leaves as it is.
#[simplex::fuzz]
fn calculate_normalizer_base_64_normalized_low_word(context: TestContext<FuzzMode>) {
    accepts(&context, u64::arb_from(NORMALIZED), |b| {
        case::calculate_normalizer_base_64(u128::from(b), false, 1)
    });
}

#[simplex::fuzz]
fn calculate_normalizer_base_64_high_word(context: TestContext<FuzzMode>) {
    accepts(&context, arb_wide_u128(), |b| {
        case::calculate_normalizer_base_64_reference(b, true)
    });
}

#[simplex::fuzz]
fn calculate_normalizer_base_64_rejects_high_word_with_low_selector(
    context: TestContext<FuzzMode>,
) {
    rejects(&context, arb_wide_u128(), |b| {
        case::calculate_normalizer_base_64_unguarded(b, false)
    });
}

#[simplex::fuzz]
fn calculate_normalizer_base_64_rejects_zero_high_word(context: TestContext<FuzzMode>) {
    rejects(&context, u64::arb_any(), |b| {
        case::calculate_normalizer_base_64_unguarded(u128::from(b), true)
    });
}

#[simplex::fuzz]
fn calculate_normalizer_base_64_rejects_zero(context: TestContext<FuzzMode>) {
    rejects(&context, Just(()), |()| {
        case::calculate_normalizer_base_64_unguarded(0, false)
    });
}

/// A low word, or a word-sized high word, with one random bit of the normalizer wrong.
#[simplex::fuzz]
fn calculate_normalizer_base_64_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u64::arb_non_zero(), any::<bool>(), 0..u64::BITS);

    rejects(&context, inputs, |(word, is_b_u128, bit)| {
        let b = if is_b_u128 {
            join(word, 0)
        } else {
            u128::from(word)
        };
        let norm = case::normalizer_reference(b, is_b_u128).expect("the word is not zero");

        case::calculate_normalizer_base_64(b, is_b_u128, norm ^ (1 << bit))
    });
}

// 8. estimate_quotient_digit_base_64

#[simplex::fuzz]
fn estimate_quotient_digit_base_64_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, arb_digit_inputs(), |(u, v)| {
        case::estimate_quotient_digit_base_64_reference(u, v)
    });
}

/// `u2 == v1` with `u1 < v0`: the quotient is still a digit, but the first estimate is
/// `2^64 - 1` and must be corrected.
#[simplex::fuzz]
fn estimate_quotient_digit_base_64_top_digits_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_equal_top_digits(), |(u, v)| {
        case::estimate_quotient_digit_base_64_reference(u, v)
    });
}

#[simplex::fuzz]
fn estimate_quotient_digit_base_64_rejects_wrong_digit(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        (arb_digit_inputs(), 0..u64::BITS),
        |((u, v), bit)| {
            let digit = case::quotient_digit_reference(u, v);

            case::estimate_quotient_digit_base_64(u, v, digit ^ (1 << bit))
        },
    );
}

// 9. div_mod_128_64

#[simplex::fuzz]
fn div_mod_128_64_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_any(), u64::arb_non_zero()),
        |(a, b)| case::div_mod_128_64_reference(a, b),
    );
}

#[simplex::fuzz]
fn div_mod_128_64_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, u128::arb_any(), case::div_mod_128_64_by_zero);
}

#[simplex::fuzz]
fn div_mod_128_64_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u64::arb_non_zero(), arb_wide_error());

    rejects(&context, inputs, |(a, b, (in_quotient, bit))| {
        let (quotient, remainder) = (a / u128::from(b), (a % u128::from(b)) as u64);
        let wrong = if in_quotient {
            (quotient ^ (1 << bit), remainder)
        } else {
            (quotient, remainder ^ (1 << (bit % u64::BITS)))
        };

        case::div_mod_128_64(a, b, wrong)
    });
}

// 10. div_mod_128

#[simplex::fuzz]
fn div_mod_128_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_any(), u128::arb_non_zero()),
        |(a, b)| case::div_mod_128_reference(a, b),
    );
}

#[simplex::fuzz]
fn div_mod_128_a_less_than_b(context: TestContext<FuzzMode>) {
    let inputs =
        u128::arb_range(0, u128::MAX - 1).prop_flat_map(|a| (Just(a), u128::arb_from(a + 1)));

    accepts(&context, inputs, |(a, b)| case::div_mod_128(a, b, (0, a)));
}

#[simplex::fuzz]
fn div_mod_128_a_equal_b(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_non_zero(), |a| {
        case::div_mod_128(a, a, (1, 0))
    });
}

/// `b <= a`, both fitting in a word.
#[simplex::fuzz]
fn div_mod_128_div_64(context: TestContext<FuzzMode>) {
    let inputs = u64::arb_non_zero().prop_flat_map(|b| (u64::arb_from(b), Just(b)));

    accepts(&context, inputs, |(a, b)| {
        case::div_mod_128_reference(u128::from(a), u128::from(b))
    });
}

/// Equal non-zero high words: the quotient is `0` or `1`, from the low words alone.
#[simplex::fuzz]
fn div_mod_128_equal_high_words(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u64::arb_non_zero(), u64::arb_any(), u64::arb_any()),
        |(high, a_low, b_low)| case::div_mod_128_reference(join(high, a_low), join(high, b_low)),
    );
}

/// Equal non-zero high words with `a_low >= b_low`: the quotient is `1`.
#[simplex::fuzz]
fn div_mod_128_quotient_is_1(context: TestContext<FuzzMode>) {
    let inputs = (u64::arb_non_zero(), u64::arb_any())
        .prop_flat_map(|(high, b_low)| (Just(high), u64::arb_from(b_low), Just(b_low)));

    accepts(&context, inputs, |(high, a_low, b_low)| {
        case::div_mod_128(
            join(high, a_low),
            join(high, b_low),
            (1, u128::from(a_low - b_low)),
        )
    });
}

/// A wide `a` and a `b` that fits in a word: `div_mod_128_64`.
#[simplex::fuzz]
fn div_mod_128_b_is_u64(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (arb_wide_u128(), u64::arb_non_zero()),
        |(a, b)| case::div_mod_128_reference(a, u128::from(b)),
    );
}

/// `a_high > b_high > 0`: Algorithm D.
#[simplex::fuzz]
fn div_mod_128_b_is_u128(context: TestContext<FuzzMode>) {
    let inputs = u64::arb_range(1, u64::MAX - 1).prop_flat_map(|b_high| {
        (
            u64::arb_from(b_high + 1),
            u64::arb_any(),
            Just(b_high),
            u64::arb_any(),
        )
    });

    accepts(&context, inputs, |(a_high, a_low, b_high, b_low)| {
        case::div_mod_128_reference(join(a_high, a_low), join(b_high, b_low))
    });
}

#[simplex::fuzz]
fn div_mod_128_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, u128::arb_any(), case::div_mod_128_by_zero);
}

#[simplex::fuzz]
fn div_mod_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_any(), u128::arb_non_zero(), arb_wide_error());

    rejects(&context, inputs, |(a, b, error)| {
        case::div_mod_128(a, b, wrong_wide((a / b, a % b), error))
    });
}
