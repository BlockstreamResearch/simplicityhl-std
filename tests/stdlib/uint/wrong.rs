use std::mem::size_of;
use std::ops::{BitXor, Shl};

use simplex::fuzz::proptest::option;
use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::Strategy;

/// A word that the arithmetic primitives return parts of: `u64`, `u128` or `U256`.
pub trait Word: Copy + From<u8> + BitXor<Output = Self> + Shl<u32, Output = Self> {}

impl<T: Copy + From<u8> + BitXor<Output = T> + Shl<u32, Output = T>> Word for T {}

fn bits<T>() -> u32 {
    (size_of::<T>() * 8) as u32
}

/// `value` with `bit` flipped.
pub fn flip<T: Word>(value: T, bit: u32) -> T {
    value ^ (T::from(1) << bit)
}

/// The `(flag, value)` result with each part wrong in turn: both ends of the value, and the
/// flag.
pub fn wrong_flagged<T: Word>((flag, value): (bool, T)) -> [(bool, T); 3] {
    [
        (flag, flip(value, 0)),
        (flag, flip(value, bits::<T>() - 1)),
        (!flag, value),
    ]
}

/// The `(high, low)` result with both ends of each half wrong in turn. The program checks only
/// the low `high_bits` of the high half.
pub fn wrong_wide<T: Word>((high, low): (T, T), high_bits: u32) -> [(T, T); 4] {
    [
        (flip(high, 0), low),
        (flip(high, high_bits - 1), low),
        (high, flip(low, 0)),
        (high, flip(low, bits::<T>() - 1)),
    ]
}

/// Which part of a `(flag, value)` result to get wrong: a bit of the value, or the flag.
pub fn arb_flagged_error<T>() -> impl Strategy<Value = Option<u32>> {
    option::of(0..bits::<T>())
}

pub fn wrong_flagged_at<T: Word>((flag, value): (bool, T), error: Option<u32>) -> (bool, T) {
    match error {
        Some(bit) => (flag, flip(value, bit)),
        None => (!flag, value),
    }
}

/// Which bit of a `(high, low)` result to flip: in the high half, and its position.
pub fn arb_wide_error<T>() -> impl Strategy<Value = (bool, u32)> {
    (any::<bool>(), 0..bits::<T>())
}

/// Flips that bit, in the high half modulo `high_bits`, the part of it the program checks.
pub fn wrong_wide_at<T: Word>(
    (high, low): (T, T),
    (in_high, bit): (bool, u32),
    high_bits: u32,
) -> (T, T) {
    if in_high {
        (flip(high, bit % high_bits), low)
    } else {
        (high, flip(low, bit))
    }
}
