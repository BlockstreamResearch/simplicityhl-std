use primitive_types::U256;

use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::fuzz::{accepts, rejects};
use crate::u256::support::{POW_128, arb_non_zero_u256, arb_range, arb_u256, join};
use crate::uint::num::UintFuzz;
use crate::uint::wrong::{arb_wide_error, flip, wrong_wide_at};

use super::case::{self, NORMALIZED, div_mod_u128, normalizer_reference};

/// A u256 with a non-zero high half.
fn arb_wide_u256() -> BoxedStrategy<U256> {
    arb_range(POW_128, U256::MAX)
}

const U64_MAX: u128 = u64::MAX as u128;

// 0. calculate_normalizer_base_128

/// A high half below `2^127`, which is scaled up.
#[simplex::fuzz]
fn calculate_normalizer_base_128_small_high_half(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_range(1, NORMALIZED - 1), u128::arb_any());

    accepts(&context, inputs, |(high, low)| {
        case::calculate_normalizer_base_128_reference(join(high, low))
    });
}

/// A high half that is already normalized, which the normalizer `1` leaves as it is.
#[simplex::fuzz]
fn calculate_normalizer_base_128_normalized_high_half(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_from(NORMALIZED), u128::arb_any()),
        |(high, low)| case::calculate_normalizer_base_128(join(high, low), 1),
    );
}

#[simplex::fuzz]
fn calculate_normalizer_base_128_rejects_zero_high_half(context: TestContext<FuzzMode>) {
    rejects(&context, u128::arb_any(), |low| {
        case::calculate_normalizer_base_128_unguarded(U256::from(low))
    });
}

/// One random bit of the normalizer is wrong.
#[simplex::fuzz]
fn calculate_normalizer_base_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_non_zero(), u128::arb_any(), 0..u128::BITS);

    rejects(&context, inputs, |(high, low, index)| {
        let b = join(high, low);
        let normalizer = normalizer_reference(b).expect("the high half is not zero");

        case::calculate_normalizer_base_128(b, normalizer ^ (1 << index))
    });
}

// 1. div_mod_256_64

#[simplex::fuzz]
fn div_mod_256_64_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u64::arb_non_zero()), |(a, b)| {
        case::div_mod_256_64_reference(a, b)
    });
}

#[simplex::fuzz]
fn div_mod_256_64_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_u256(), case::div_mod_256_64_by_zero);
}

#[simplex::fuzz]
fn div_mod_256_64_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), u64::arb_non_zero(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, (in_quotient, index))| {
        let (quotient, remainder) = a.div_mod(U256::from(b));
        let remainder = remainder.low_u64();
        let wrong = if in_quotient {
            (flip(quotient, index), remainder)
        } else {
            (quotient, remainder ^ (1 << (index % u64::BITS)))
        };

        case::div_mod_256_64(a, b, wrong)
    });
}

// 2. algorithm_d_256_128

#[simplex::fuzz]
fn algorithm_d_256_128_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (arb_u256(), u128::arb_from(U64_MAX + 1)),
        |(a, b)| case::algorithm_d_256_128_reference(a, b),
    );
}

#[simplex::fuzz]
fn algorithm_d_256_128_a_equal_b(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_from(U64_MAX + 1), |b| {
        case::algorithm_d_256_128(U256::from(b), b, (U256::one(), 0))
    });
}

/// A divisor that fits in a word, a zero one included.
#[simplex::fuzz]
fn algorithm_d_256_128_rejects_narrow_divisor(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        (arb_u256(), u128::arb_range(0, U64_MAX)),
        |(a, b)| case::algorithm_d_256_128_unguarded(a, b),
    );
}

#[simplex::fuzz]
fn algorithm_d_256_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (
        arb_u256(),
        u128::arb_from(U64_MAX + 1),
        arb_wide_error::<U256>(),
    );

    rejects(&context, inputs, |(a, b, (in_quotient, index))| {
        let (quotient, remainder) = div_mod_u128(a, b);
        let wrong = if in_quotient {
            (flip(quotient, index), remainder)
        } else {
            (quotient, remainder ^ (1 << (index % u128::BITS)))
        };

        case::algorithm_d_256_128(a, b, wrong)
    });
}

// 3. div_mod_256_128

#[simplex::fuzz]
fn div_mod_256_128_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u128::arb_non_zero()), |(a, b)| {
        case::div_mod_256_128_reference(a, b)
    });
}

/// A divisor that fits in a word: `div_mod_256_64`.
#[simplex::fuzz]
fn div_mod_256_128_b_is_u64(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (arb_u256(), u128::arb_range(1, U64_MAX)),
        |(a, b)| case::div_mod_256_128_reference(a, b),
    );
}

#[simplex::fuzz]
fn div_mod_256_128_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_u256(), case::div_mod_256_128_by_zero);
}

#[simplex::fuzz]
fn div_mod_256_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), u128::arb_non_zero(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, (in_quotient, index))| {
        let (quotient, remainder) = div_mod_u128(a, b);
        let wrong = if in_quotient {
            (flip(quotient, index), remainder)
        } else {
            (quotient, remainder ^ (1 << (index % u128::BITS)))
        };

        case::div_mod_256_128(a, b, wrong)
    });
}

// 4. div_mod_256

#[simplex::fuzz]
fn div_mod_256_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), arb_non_zero_u256()), |(a, b)| {
        case::div_mod_256_reference(a, b)
    });
}

#[simplex::fuzz]
fn div_mod_256_a_less_than_b(context: TestContext<FuzzMode>) {
    let inputs = arb_range(U256::zero(), U256::MAX - 1)
        .prop_flat_map(|a| (Just(a), arb_range(a + 1, U256::MAX)));

    accepts(&context, inputs, |(a, b)| {
        case::div_mod_256(a, b, (U256::zero(), a))
    });
}

#[simplex::fuzz]
fn div_mod_256_a_equal_b(context: TestContext<FuzzMode>) {
    accepts(&context, arb_non_zero_u256(), |a| {
        case::div_mod_256(a, a, (U256::one(), U256::zero()))
    });
}

/// `b <= a`, both fitting in a half.
#[simplex::fuzz]
fn div_mod_256_div_128(context: TestContext<FuzzMode>) {
    let inputs = u128::arb_non_zero().prop_flat_map(|b| (u128::arb_from(b), Just(b)));

    accepts(&context, inputs, |(a, b)| {
        case::div_mod_256_reference(U256::from(a), U256::from(b))
    });
}

/// Equal non-zero high halves: the quotient is `0` or `1`, from the low halves alone.
#[simplex::fuzz]
fn div_mod_256_equal_high_halves(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_non_zero(), u128::arb_any(), u128::arb_any()),
        |(high, a_low, b_low)| case::div_mod_256_reference(join(high, a_low), join(high, b_low)),
    );
}

/// Equal non-zero high halves with `a_low >= b_low`: the quotient is `1`.
#[simplex::fuzz]
fn div_mod_256_quotient_is_1(context: TestContext<FuzzMode>) {
    let inputs = (u128::arb_non_zero(), u128::arb_any())
        .prop_flat_map(|(high, b_low)| (Just(high), u128::arb_from(b_low), Just(b_low)));

    accepts(&context, inputs, |(high, a_low, b_low)| {
        case::div_mod_256(
            join(high, a_low),
            join(high, b_low),
            (U256::one(), U256::from(a_low - b_low)),
        )
    });
}

/// A wide `a` and a `b` that fits in a half: `div_mod_256_128`.
#[simplex::fuzz]
fn div_mod_256_b_is_u128(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (arb_wide_u256(), u128::arb_non_zero()),
        |(a, b)| case::div_mod_256_reference(a, U256::from(b)),
    );
}

/// `a_high > b_high > 0`: Algorithm D.
#[simplex::fuzz]
fn div_mod_256_b_is_u256(context: TestContext<FuzzMode>) {
    let inputs = u128::arb_range(1, u128::MAX - 1).prop_flat_map(|b_high| {
        (
            u128::arb_from(b_high + 1),
            u128::arb_any(),
            Just(b_high),
            u128::arb_any(),
        )
    });

    accepts(&context, inputs, |(a_high, a_low, b_high, b_low)| {
        case::div_mod_256_reference(join(a_high, a_low), join(b_high, b_low))
    });
}

/// A normalized divisor (`b >= 2^255`) and `a > b` with a higher high half: the normalizer is
/// `1` and the quotient `1`, estimated exactly.
#[simplex::fuzz]
fn div_mod_256_normalized_divisor(context: TestContext<FuzzMode>) {
    let inputs = u128::arb_range(NORMALIZED, u128::MAX - 1).prop_flat_map(|b_high| {
        (
            u128::arb_from(b_high + 1),
            u128::arb_any(),
            Just(b_high),
            u128::arb_any(),
        )
    });

    accepts(&context, inputs, |(a_high, a_low, b_high, b_low)| {
        case::div_mod_256_reference(join(a_high, a_low), join(b_high, b_low))
    });
}

/// `b_high` in `2^126..2^127`, so the normalizer is `2`, and `a = (2 * b_high, a_low)` with
/// `a_low < min(2^127, 2 * b_low)`: the quotient digit is estimated as `2`, one too large, and
/// corrected to `1`.
#[simplex::fuzz]
fn div_mod_256_quotient_digit_corrected(context: TestContext<FuzzMode>) {
    let inputs = (
        u128::arb_range(NORMALIZED >> 1, NORMALIZED - 1),
        u128::arb_range(1, NORMALIZED - 1),
    )
        .prop_flat_map(|(b_high, b_low)| {
            let a_low = u128::arb_range(0, (2 * b_low).min(NORMALIZED) - 1);

            (Just(b_high), Just(b_low), a_low)
        });

    accepts(&context, inputs, |(b_high, b_low, a_low)| {
        case::div_mod_256(
            join(2 * b_high, a_low),
            join(b_high, b_low),
            (U256::one(), join(b_high, a_low) - U256::from(b_low)),
        )
    });
}

#[simplex::fuzz]
fn div_mod_256_rejects_div_by_zero(context: TestContext<FuzzMode>) {
    rejects(&context, arb_u256(), case::div_mod_256_by_zero);
}

#[simplex::fuzz]
fn div_mod_256_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), arb_non_zero_u256(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        case::div_mod_256(a, b, wrong_wide_at(a.div_mod(b), error, 256))
    });
}
