use primitive_types::U256;

use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::strategy::Strategy;

use crate::common::fuzz::{accepts, rejects};
use crate::u256::support::{arb_arith, arb_range, arb_u256, join};
use crate::uint::math::ops::Domain::{Fails, Fits};
use crate::uint::num::Arith::Sub;
use crate::uint::num::{Halves, UintFuzz};
use crate::uint::wrong::{
    arb_flagged_error, arb_wide_error, flip, wrong_flagged_at, wrong_wide_at,
};

use super::case::{self, BORROW, NO_BORROW, mul_512_128_reference, mul_wide, sub_reference};

/// `b <= MAX / a`, so `a * b` fits.
fn arb_fitting_mul_256_128() -> impl Strategy<Value = (U256, u128)> {
    arb_range(U256::one(), U256::MAX).prop_flat_map(|a| {
        let max_b = (U256::MAX / a).min(U256::from(u128::MAX));

        (
            Just(a),
            arb_range(U256::zero(), max_b).prop_map(|b| b.low_u128()),
        )
    })
}

// 0. sub_256_borrow

#[simplex::fuzz]
fn sub_256_borrow_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), arb_u256()), |(a, b)| {
        case::sub_256_borrow_reference(a, b)
    });
}

/// `b <= a`, biased like the shared `checked_sub` tests: no borrow.
#[simplex::fuzz]
fn sub_256_borrow_fits(context: TestContext<FuzzMode>) {
    accepts(&context, arb_arith(Sub, Fits), |(a, b)| {
        case::sub_256_borrow(a, b, (NO_BORROW, a - b))
    });
}

/// `b > a`: borrows, with the wrapped difference.
#[simplex::fuzz]
fn sub_256_borrow_underflows(context: TestContext<FuzzMode>) {
    accepts(&context, arb_arith(Sub, Fails), |(a, b)| {
        case::sub_256_borrow(a, b, (BORROW, a.overflowing_sub(b).0))
    });
}

#[simplex::fuzz]
fn sub_256_borrow_equal_operands(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u256(), |a| {
        case::sub_256_borrow(a, a, (NO_BORROW, U256::zero()))
    });
}

/// Equal low halves, so the low half never borrows from the high one.
#[simplex::fuzz]
fn sub_256_borrow_equal_low_halves(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u128::arb_any()), |(a, b_high)| {
        case::sub_256_borrow_reference(a, join(b_high, a.halves().1))
    });
}

/// `a_low = u128::MAX` and `b_low = 0`: the low half differs by a whole half.
#[simplex::fuzz]
fn sub_256_borrow_max_low_difference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (u128::arb_any(), u128::arb_any()),
        |(a_high, b_high)| case::sub_256_borrow_reference(join(a_high, u128::MAX), join(b_high, 0)),
    );
}

#[simplex::fuzz]
fn sub_256_borrow_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), arb_u256(), arb_flagged_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        case::sub_256_borrow(a, b, wrong_flagged_at(sub_reference(a, b), error))
    });
}

// 1. mul_256_wide

#[simplex::fuzz]
fn mul_256_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), arb_u256()), |(a, b)| {
        case::mul_256_wide_reference(a, b)
    });
}

#[simplex::fuzz]
fn mul_256_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), arb_u256(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        case::mul_256_wide(a, b, wrong_wide_at(mul_wide(a, b), error, 256))
    });
}

// 2. mul_256_64_wide

#[simplex::fuzz]
fn mul_256_64_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u64::arb_any()), |(a, b)| {
        case::mul_256_64_wide_reference(a, b)
    });
}

#[simplex::fuzz]
fn mul_256_64_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), u64::arb_any(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        let expected = mul_wide(a, U256::from(b));

        case::mul_256_64_wide(a, b, wrong_wide_at(expected, error, 64))
    });
}

// 3. mul_256_128_wide

#[simplex::fuzz]
fn mul_256_128_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u128::arb_any()), |(a, b)| {
        case::mul_256_128_wide_reference(a, b)
    });
}

#[simplex::fuzz]
fn mul_256_128_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), u128::arb_any(), arb_wide_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        let expected = mul_wide(a, U256::from(b));

        case::mul_256_128_wide(a, b, wrong_wide_at(expected, error, 128))
    });
}

// 4. mul_512_128_wide

#[simplex::fuzz]
fn mul_512_128_wide_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (arb_u256(), arb_u256(), u128::arb_any()),
        |(a_high, a_low, c)| case::mul_512_128_wide_reference((a_high, a_low), c),
    );
}

/// One random word of the 640-bit product is off by one.
#[simplex::fuzz]
fn mul_512_128_wide_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), arb_u256(), u128::arb_any(), 0..3u8);

    rejects(&context, inputs, |(a_high, a_low, c, word)| {
        let (top, middle, low) = mul_512_128_reference((a_high, a_low), c);
        let wrong = match word {
            0 => (top ^ 1, middle, low),
            1 => (top, middle ^ U256::one(), low),
            _ => (top, middle, low ^ U256::one()),
        };

        case::mul_512_128_wide((a_high, a_low), c, wrong)
    });
}

// 5. mul_256_128

#[simplex::fuzz]
fn mul_256_128_fitting(context: TestContext<FuzzMode>) {
    accepts(&context, arb_fitting_mul_256_128(), |(a, b)| {
        case::mul_256_128_reference(a, b)
    });
}

/// `b > MAX / a`, biased towards the smallest overflowing `b`.
#[simplex::fuzz]
fn mul_256_128_rejects_overflow(context: TestContext<FuzzMode>) {
    let inputs = arb_range(U256::from(2) << 128, U256::MAX).prop_flat_map(|a| {
        let first = U256::MAX / a + 1;

        (
            Just(a),
            simplex::fuzz::proptest::prop_oneof![
                Just(first),
                arb_range(first, U256::from(u128::MAX)),
            ],
        )
    });

    rejects(&context, inputs, |(a, b)| {
        case::mul_256_128_unguarded(a, b.low_u128())
    });
}

#[simplex::fuzz]
fn mul_256_128_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_fitting_mul_256_128(), 0..256u32);

    rejects(&context, inputs, |((a, b), index)| {
        let (_, low) = mul_wide(a, U256::from(b));

        case::mul_256_128(a, b, flip(low, index))
    });
}
