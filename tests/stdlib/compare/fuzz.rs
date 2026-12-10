use simplex::either::Either;
use simplex::fuzz::proptest::prelude::any;
use std::fmt::Debug;
use std::ops::{BitXor, Shl};

use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};
use crate::common::numerics::{U256, Uint, u256};
use crate::common::u256_wrapper::U256Wrapper;
use crate::common::uint::TestUint;
use crate::compare::case::{self, Amount1, Confidential1};

fn arb_u1() -> impl Strategy<Value = u8> {
    any::<bool>().prop_map(u8::from)
}

fn arb_u64() -> impl Strategy<Value = u64> {
    any::<u64>()
}

fn arb_u256() -> impl Strategy<Value = U256> {
    any::<U256>()
}

fn arb_u256_int() -> impl Strategy<Value = U256Wrapper> {
    arb_u256().prop_map(|bytes| U256Wrapper(Uint::from_big_endian(&bytes)))
}

fn arb_confidential1() -> impl Strategy<Value = Confidential1> {
    (arb_u1(), arb_u256())
}

fn arb_amount1_confidential() -> impl Strategy<Value = Amount1> {
    arb_confidential1().prop_map(Either::Left)
}

fn arb_amount1_explicit() -> impl Strategy<Value = Amount1> {
    arb_u64().prop_map(Either::Right)
}

fn arb_distinct<T: PartialEq + Debug>(
    values: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = (T, T)> {
    let values: BoxedStrategy<T> = values.boxed();

    (values.clone(), values).prop_filter("distinct values", |(a, b)| a != b)
}

fn arb_distinct_near<T>(values: impl Strategy<Value = T> + 'static) -> impl Strategy<Value = (T, T)>
where
    T: TestUint + Shl<Output = T> + BitXor<Output = T> + From<u8> + PartialEq + Debug + 'static,
{
    let values: BoxedStrategy<T> = values.boxed();

    prop_oneof![
        arb_distinct(values.clone()),
        (values, 0..T::BITS).prop_map(|(a, bit)| (a, a ^ (T::ONE << T::from(bit as u8)))),
    ]
}

fn arb_confidential_distinct_parity_bits() -> impl Strategy<Value = (Confidential1, Confidential1)>
{
    // parity bit differs, commitment identical
    (arb_distinct(arb_u1()), arb_u256()).prop_map(|((b1, b2), c)| ((b1, c), (b2, c)))
}

fn arb_confidential_distinct_near_commitment()
-> impl Strategy<Value = (Confidential1, Confidential1)> {
    // parity bit identical, commitment differ by one bit
    (arb_u1(), arb_distinct_near(arb_u256_int()))
        .prop_map(|(t, (c1, c2))| ((t, c1.to_be_bytes()), (t, c2.to_be_bytes())))
}

fn arb_confidential_distinct_near() -> impl Strategy<Value = (Confidential1, Confidential1)> {
    // both differ
    (arb_distinct(arb_u1()), arb_distinct_near(arb_u256_int()))
        .prop_map(|((b1, b2), (c1, c2))| ((b1, c1.to_be_bytes()), (b2, c2.to_be_bytes())))
}

// 0. eq_confidential1
#[simplex::fuzz]
fn eq_confidential1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_confidential1(), |a| {
        case::eq_confidential1(a, a, true)
    });

    rejects(&context, arb_confidential1(), |a| {
        case::eq_confidential1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_confidential1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_confidential1(a, b, false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_confidential1(a, b, false),
    );
    accepts(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_confidential1(a, b, false)
    });

    rejects(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_confidential1(a, b, true)
    });
}

// 1. eq_amount1
#[simplex::fuzz]
fn eq_amount1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::eq_amount1(a, a, true)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::eq_amount1(a, a, true)
    });

    rejects(&context, arb_amount1_confidential(), |a| {
        case::eq_amount1(a, a, false)
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::eq_amount1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_amount1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_amount1(Either::Left(a), Either::Left(b), false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_amount1(Either::Left(a), Either::Left(b), false),
    );
    accepts(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_amount1(Either::Left(a), Either::Left(b), false)
    });

    accepts(&context, arb_distinct_near(arb_u64()), |(a, b)| {
        case::eq_amount1(Either::Right(a), Either::Right(b), false)
    });

    accepts(
        &context,
        (arb_u64(), arb_confidential1()),
        |(explicit, conf)| case::eq_amount1(Either::Right(explicit), Either::Left(conf), false),
    );
    accepts(
        &context,
        (arb_u64(), arb_confidential1()),
        |(explicit, conf)| case::eq_amount1(Either::Left(conf), Either::Right(explicit), false),
    );

    rejects(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_amount1(Either::Left(a), Either::Left(b), true)
    });
    rejects(&context, arb_distinct_near(arb_u64()), |(a, b)| {
        case::eq_amount1(Either::Right(a), Either::Right(b), true)
    });
}

// 2. eq_token_amount1
#[simplex::fuzz]
fn eq_token_amount1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::eq_token_amount1(a, a, true)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::eq_token_amount1(a, a, true)
    });

    rejects(&context, arb_amount1_confidential(), |a| {
        case::eq_token_amount1(a, a, false)
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::eq_token_amount1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_token_amount1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_token_amount1(Either::Left(a), Either::Left(b), false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_token_amount1(Either::Left(a), Either::Left(b), false),
    );
    accepts(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_token_amount1(Either::Left(a), Either::Left(b), false)
    });

    accepts(&context, arb_distinct_near(arb_u64()), |(a, b)| {
        case::eq_token_amount1(Either::Right(a), Either::Right(b), false)
    });

    accepts(&context, arb_u64(), |a| {
        case::eq_token_amount1(Either::Right(a), Either::Left((0, u256(a.into()))), false)
    });
    accepts(
        &context,
        (arb_u64(), arb_confidential1()),
        |(explicit, conf)| {
            case::eq_token_amount1(Either::Left(conf), Either::Right(explicit), false)
        },
    );

    rejects(&context, arb_confidential_distinct_near(), |(a, b)| {
        case::eq_token_amount1(Either::Left(a), Either::Left(b), true)
    });
    rejects(&context, arb_distinct_near(arb_u64()), |(a, b)| {
        case::eq_token_amount1(Either::Right(a), Either::Right(b), true)
    });
}
