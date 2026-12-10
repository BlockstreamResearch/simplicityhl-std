use std::fmt::Debug;
use std::ops::{BitXor, Shl};

use simplex::either::Either;
use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::confidential::{Amount1, Confidential1};
use crate::common::numerics::{U256, Uint};
use crate::common::u256_wrapper::U256Wrapper;
use crate::common::uint::TestUint;

/// Two different values.
pub fn arb_distinct<T: PartialEq + Debug>(
    values: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = (T, T)> {
    let values: BoxedStrategy<T> = values.boxed();

    (values.clone(), values).prop_filter("distinct values", |(a, b)| a != b)
}

/// Two different values, half of the time one bit apart, the closest that unequal values get.
pub fn arb_distinct_near<T>(
    values: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = (T, T)>
where
    T: TestUint + Shl<u32, Output = T> + BitXor<Output = T> + Debug + 'static,
{
    let values: BoxedStrategy<T> = values.boxed();

    prop_oneof![
        arb_distinct(values.clone()),
        (values, 0..T::BITS).prop_map(|(a, bit)| (a, a ^ (T::ONE << bit))),
    ]
}

pub fn arb_u1() -> impl Strategy<Value = u8> {
    any::<bool>().prop_map(u8::from)
}

pub fn arb_bool() -> impl Strategy<Value = bool> {
    any::<bool>()
}

pub fn arb_u8() -> impl Strategy<Value = u8> {
    any::<u8>()
}

pub fn arb_u16() -> impl Strategy<Value = u16> {
    any::<u16>()
}

pub fn arb_u32() -> impl Strategy<Value = u32> {
    any::<u32>()
}

pub fn arb_u64() -> impl Strategy<Value = u64> {
    any::<u64>()
}

pub fn arb_u128() -> impl Strategy<Value = u128> {
    any::<u128>()
}

pub fn arb_u256() -> impl Strategy<Value = U256> {
    any::<U256>()
}

pub fn arb_u256_int() -> impl Strategy<Value = U256Wrapper> {
    arb_u256().prop_map(|bytes| U256Wrapper(Uint::from_big_endian(&bytes)))
}

pub fn arb_confidential1() -> impl Strategy<Value = Confidential1> {
    (arb_u1(), arb_u256())
}

pub fn arb_amount1_confidential() -> impl Strategy<Value = Amount1> {
    arb_confidential1().prop_map(Either::Left)
}

pub fn arb_amount1_explicit() -> impl Strategy<Value = Amount1> {
    arb_u64().prop_map(Either::Right)
}

/// Parity bit differs, commitment identical
pub fn arb_confidential_distinct_parity_bits()
-> impl Strategy<Value = (Confidential1, Confidential1)> {
    (arb_distinct(arb_u1()), arb_u256()).prop_map(|((b1, b2), c)| ((b1, c), (b2, c)))
}

/// Parity bit identical, commitment differ
pub fn arb_confidential_distinct_near_commitment()
-> impl Strategy<Value = (Confidential1, Confidential1)> {
    (arb_u1(), arb_distinct_near(arb_u256_int()))
        .prop_map(|(t, (c1, c2))| ((t, c1.to_be_bytes()), (t, c2.to_be_bytes())))
}

/// Both parity bit and commitment differ
pub fn arb_confidential_distinct_both() -> impl Strategy<Value = (Confidential1, Confidential1)> {
    (arb_distinct(arb_u1()), arb_distinct_near(arb_u256_int()))
        .prop_map(|((b1, b2), (c1, c2))| ((b1, c1.to_be_bytes()), (b2, c2.to_be_bytes())))
}
