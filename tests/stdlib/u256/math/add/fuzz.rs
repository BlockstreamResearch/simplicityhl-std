use primitive_types::U256;

use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::{Just, any};
use simplex::fuzz::proptest::strategy::Strategy;

use crate::common::fuzz::{accepts, rejects};
use crate::u256::support::{arb_arith, arb_non_zero_u256, arb_range, arb_u256};
use crate::uint::math::ops::Domain::{Fails, Fits};
use crate::uint::num::Arith::Add;
use crate::uint::num::UintFuzz;
use crate::uint::wrong::{arb_flagged_error, wrong_flagged_at};

use super::case::{self, CARRY, NO_CARRY, add_reference};

// 0. add_256_carry

#[simplex::fuzz]
fn add_256_carry_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), arb_u256()), |(a, b)| {
        case::add_256_carry_reference(a, b)
    });
}

/// `b <= MAX - a`, biased like the shared `checked_add` tests: no carry out.
#[simplex::fuzz]
fn add_256_carry_fits(context: TestContext<FuzzMode>) {
    accepts(&context, arb_arith(Add, Fits), |(a, b)| {
        case::add_256_carry(a, b, (NO_CARRY, a + b))
    });
}

/// `b > MAX - a`: carries out, with the wrapped sum.
#[simplex::fuzz]
fn add_256_carry_overflows(context: TestContext<FuzzMode>) {
    accepts(&context, arb_arith(Add, Fails), |(a, b)| {
        case::add_256_carry(a, b, (CARRY, a.overflowing_add(b).0))
    });
}

#[simplex::fuzz]
fn add_256_carry_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), arb_u256(), arb_flagged_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        case::add_256_carry(a, b, wrong_flagged_at(add_reference(NO_CARRY, a, b), error))
    });
}

// 1. add_256_128_carry

#[simplex::fuzz]
fn add_256_128_carry_matches_reference(context: TestContext<FuzzMode>) {
    accepts(&context, (arb_u256(), u128::arb_any()), |(a, b)| {
        case::add_256_128_carry_reference(a, b)
    });
}

/// `a` close enough to `MAX` that a u128 `b > MAX - a` carries out.
#[simplex::fuzz]
fn add_256_128_carry_overflows(context: TestContext<FuzzMode>) {
    let inputs = arb_range(U256::MAX - u128::MAX + 1, U256::MAX).prop_flat_map(|a| {
        let first = (U256::MAX - a).low_u128() + 1;

        (Just(a), u128::arb_from(first))
    });

    accepts(&context, inputs, |(a, b)| {
        case::add_256_128_carry(a, b, (CARRY, a.overflowing_add(U256::from(b)).0))
    });
}

#[simplex::fuzz]
fn add_256_128_carry_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (arb_u256(), u128::arb_any(), arb_flagged_error::<U256>());

    rejects(&context, inputs, |(a, b, error)| {
        let expected = add_reference(NO_CARRY, a, U256::from(b));

        case::add_256_128_carry(a, b, wrong_flagged_at(expected, error))
    });
}

// 2. full_add_256

#[simplex::fuzz]
fn full_add_256_matches_reference(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        (any::<bool>(), arb_u256(), arb_u256()),
        |(carry, a, b)| case::full_add_256_reference(carry, a, b),
    );
}

/// `b = MAX - a` with the input carry set: only the input carry overflows.
#[simplex::fuzz]
fn full_add_256_carry_alone_overflows(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u256(), |a| {
        case::full_add_256(CARRY, a, U256::MAX - a, (CARRY, U256::zero()))
    });
}

/// `a = MAX` and the input carry set: any `b` carries out.
#[simplex::fuzz]
fn full_add_256_overflows_with_carry(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u256(), |b| {
        case::full_add_256(CARRY, U256::MAX, b, (CARRY, b))
    });
}

#[simplex::fuzz]
fn full_add_256_rejects_wrong_result(context: TestContext<FuzzMode>) {
    let inputs = (
        any::<bool>(),
        arb_u256(),
        arb_u256(),
        arb_flagged_error::<U256>(),
    );

    rejects(&context, inputs, |(carry, a, b, error)| {
        case::full_add_256(
            carry,
            a,
            b,
            wrong_flagged_at(add_reference(carry, a, b), error),
        )
    });
}

#[simplex::fuzz]
fn full_add_256_rejects_ignored_carry(context: TestContext<FuzzMode>) {
    rejects(&context, (arb_u256(), arb_non_zero_u256()), |(a, b)| {
        case::full_add_256(CARRY, a, b, add_reference(NO_CARRY, a, b))
    });
}
