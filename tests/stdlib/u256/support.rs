use primitive_types::U256;

use simplex::fuzz::proptest::option;
use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::u256_wrapper::U256Wrapper;
use crate::common::uint::TestUint;
use crate::uint::check::{edge_pairs, edges};
use crate::uint::math::ops::Domain;
use crate::uint::num::{Arith, UintFuzz};

/// `2^128`, the smallest value with a non-zero high half.
pub const POW_128: U256 = U256([0, 0, 1, 0]);

pub const POW_129: U256 = U256([0, 0, 2, 0]);

pub const POW_192: U256 = U256([0, 0, 0, 1]);

/// `2^255`, the top bit of a u256.
pub const POW_255: U256 = U256([0, 0, 0, 1 << 63]);

/// Includes both sides of the boundary between the halves and of the top bit.
pub fn values() -> Vec<U256> {
    edges::<U256Wrapper>(U256Wrapper::BITS)
        .into_iter()
        .map(|value| value.0)
        .collect()
}

pub fn pairs() -> impl Iterator<Item = (U256, U256)> {
    edge_pairs::<U256Wrapper>(U256Wrapper::BITS).map(|(a, b)| (a.0, b.0))
}

/// Includes both sides of the boundary between the words and of `2^127`.
pub fn halves() -> Vec<u128> {
    edges::<u128>(u128::BITS)
}

/// Includes both sides of `2^63`, the top bit of a word.
pub fn words() -> Vec<u64> {
    edges::<u64>(u64::BITS)
}

/// The witness encoding of a u256.
pub fn be(value: U256) -> [u8; 32] {
    value.to_big_endian()
}

pub fn join(high: u128, low: u128) -> U256 {
    (U256::from(high) << 128) | U256::from(low)
}

pub fn bit(index: u32) -> U256 {
    U256::one() << index as usize
}

pub fn arb_u256() -> BoxedStrategy<U256> {
    U256Wrapper::arb_any().prop_map(|value| value.0).boxed()
}

pub fn arb_non_zero_u256() -> BoxedStrategy<U256> {
    U256Wrapper::arb_non_zero()
        .prop_map(|value| value.0)
        .boxed()
}

/// A value in `low..=high`.
pub fn arb_range(low: U256, high: U256) -> BoxedStrategy<U256> {
    U256Wrapper::arb_range(U256Wrapper(low), U256Wrapper(high))
        .prop_map(|value| value.0)
        .boxed()
}

/// Operands of `op` in `domain`, as the shared `uint::math` tests draw them.
pub fn arb_arith(op: Arith, domain: Domain) -> BoxedStrategy<(U256, U256)> {
    op.inputs::<U256Wrapper>(domain)
        .prop_map(|(a, b)| (a.0, b.0))
        .boxed()
}

/// Which part of a `(flag, value)` result to get wrong: a bit of the value, or the flag.
pub fn arb_flagged_error() -> impl Strategy<Value = Option<u32>> {
    option::of(0..U256Wrapper::BITS)
}

pub fn wrong_flagged((flag, value): (bool, U256), error: Option<u32>) -> (bool, U256) {
    match error {
        Some(index) => (flag, value ^ bit(index)),
        None => (!flag, value),
    }
}

/// Which bit of a `(high, low)` result to flip: in the high half, and its position.
pub fn arb_wide_error() -> impl Strategy<Value = (bool, u32)> {
    (any::<bool>(), 0..U256Wrapper::BITS)
}

/// The contract checks only the low `high_bits` of the high half.
pub fn wrong_wide(
    (high, low): (U256, U256),
    (in_high, index): (bool, u32),
    high_bits: u32,
) -> (U256, U256) {
    if in_high {
        (high ^ bit(index % high_bits), low)
    } else {
        (high, low ^ bit(index))
    }
}
