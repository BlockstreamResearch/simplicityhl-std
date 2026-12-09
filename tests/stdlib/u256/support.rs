use primitive_types::U256;

use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::u256_wrapper::U256Wrapper;
use crate::uint::num::UintFuzz;

/// `2^128`, the smallest value with a non-zero high half.
pub const POW_128: U256 = U256([0, 0, 1, 0]);

pub const POW_129: U256 = U256([0, 0, 2, 0]);

pub const POW_192: U256 = U256([0, 0, 0, 1]);

/// `2^255`, the top bit of a u256.
pub const POW_255: U256 = U256([0, 0, 0, 1 << 63]);

/// A value in `low..=high`.
pub fn arb_range(low: U256, high: U256) -> BoxedStrategy<U256> {
    U256Wrapper::arb_range(U256Wrapper(low), U256Wrapper(high))
        .prop_map(|value| value.0)
        .boxed()
}
