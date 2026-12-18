use primitive_types::U256;

use simplicityhl_std::artifacts::tests::u128::math::primitives::PrimitivesProgram as U128PrimitivesTestProgram;
use simplicityhl_std::artifacts::tests::u128::math::primitives::derived_primitives::{
    PrimitivesArguments as U128PrimitivesTestArguments,
    PrimitivesWitness as U128PrimitivesTestWitness,
};

use crate::common::case::DispatchCase;
use crate::uint::num::{Halves, UintFuzz};

/// Set to `1 << 63` because a `u64` limb in base 2^64 is considered "normalized" when its
/// most significant bit (bit 63) is `1`, meaning its value is at least 2^63.
pub const NORMALIZED: u64 = 1 << 63;

#[derive(Clone, Copy)]
enum FunctionToTest {
    Add128Carry = 0,
    Add128_64Carry = 1,
    FullAdd128 = 2,
    Sub128Borrow = 3,
    FullSub128 = 4,
    Mul128Wide = 5,
    Mul128_64Wide = 6,
    CalculateNormalizerBase64 = 7,
    EstimateQuotientDigitBase64 = 8,
    DivMod128_64 = 9,
    DivMod128 = 10,
}

/// A carry or borrow beside the wrapped result.
pub type Flagged = (bool, u128);

pub const CARRY: bool = true;
pub const NO_CARRY: bool = false;

pub const BORROW: bool = true;
pub const NO_BORROW: bool = false;

/// A 256-bit value as `(high, low)` halves.
pub type Wide = (u128, u128);

#[derive(Clone, Debug)]
pub struct Case {
    witness: U128PrimitivesTestWitness,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U128PrimitivesTestWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                expected: None,
                expected_bool: false,
                second_expected: 0,
            },
        }
    }

    fn args(mut self, first_arg: u128, second_arg: u128) -> Self {
        self.witness.first_arg = first_arg;
        self.witness.second_arg = second_arg;
        self
    }

    fn expect(mut self, expected: u128) -> Self {
        self.witness.expected = Some(expected);
        self
    }

    fn flag(mut self, expected_bool: bool) -> Self {
        self.witness.expected_bool = expected_bool;
        self
    }

    /// `second_expected`: the low half or the remainder of a result, or an input carry.
    fn second(mut self, second_expected: u128) -> Self {
        self.witness.second_expected = second_expected;
        self
    }

    /// Drops `expected`, which every arm `unwrap`s.
    pub fn without_expected(mut self) -> Self {
        self.witness.expected = None;
        self
    }

    fn expect_flagged(self, (flag, value): Flagged) -> Self {
        self.expect(value).flag(flag)
    }

    fn expect_wide(self, (high, low): Wide) -> Self {
        self.expect(high).second(low)
    }
}

impl DispatchCase for Case {
    type Program = U128PrimitivesTestProgram;

    const PROGRAM_NAME: &'static str = "u128::math::primitives";

    fn arguments() -> U128PrimitivesTestArguments {
        U128PrimitivesTestArguments {}
    }

    fn into_witness(self) -> U128PrimitivesTestWitness {
        self.witness
    }

    fn program() -> U128PrimitivesTestProgram {
        U128PrimitivesTestProgram::new(Self::arguments())
    }
}

// 0. add_128_carry

pub fn add_128_carry(a: u128, b: u128, expected: Flagged) -> Case {
    Case::new(FunctionToTest::Add128Carry)
        .args(a, b)
        .expect_flagged(expected)
}

pub fn add_128_carry_reference(a: u128, b: u128) -> Case {
    add_128_carry(a, b, add_reference(NO_CARRY, a, b))
}

// 1. add_128_64_carry

pub fn add_128_64_carry(a: u128, b: u64, expected: Flagged) -> Case {
    Case::new(FunctionToTest::Add128_64Carry)
        .args(a, u128::from(b))
        .expect_flagged(expected)
}

pub fn add_128_64_carry_reference(a: u128, b: u64) -> Case {
    add_128_64_carry(a, b, add_reference(NO_CARRY, a, u128::from(b)))
}

// 2. full_add_128

/// The contract passes `second_expected == 1` as the input carry.
pub fn full_add_128(carry: bool, a: u128, b: u128, expected: Flagged) -> Case {
    Case::new(FunctionToTest::FullAdd128)
        .args(a, b)
        .second(u128::from(carry))
        .expect_flagged(expected)
}

pub fn full_add_128_reference(carry: bool, a: u128, b: u128) -> Case {
    full_add_128(carry, a, b, add_reference(carry, a, b))
}

// 3. sub_128_borrow

pub fn sub_128_borrow(a: u128, b: u128, expected: Flagged) -> Case {
    Case::new(FunctionToTest::Sub128Borrow)
        .args(a, b)
        .expect_flagged(expected)
}

pub fn sub_128_borrow_reference(a: u128, b: u128) -> Case {
    sub_128_borrow(a, b, sub_reference(NO_BORROW, a, b))
}

// 4. full_sub_128

/// The contract passes `second_expected == 1` as the input borrow.
pub fn full_sub_128(borrow: bool, a: u128, b: u128, expected: Flagged) -> Case {
    Case::new(FunctionToTest::FullSub128)
        .args(a, b)
        .second(u128::from(borrow))
        .expect_flagged(expected)
}

pub fn full_sub_128_reference(borrow: bool, a: u128, b: u128) -> Case {
    full_sub_128(borrow, a, b, sub_reference(borrow, a, b))
}

// 5. mul_128_wide

pub fn mul_128_wide(a: u128, b: u128, expected: Wide) -> Case {
    Case::new(FunctionToTest::Mul128Wide)
        .args(a, b)
        .expect_wide(expected)
}

pub fn mul_128_wide_reference(a: u128, b: u128) -> Case {
    mul_128_wide(a, b, a.mul_wide(b))
}

// 6. mul_128_64_wide

pub fn mul_128_64_wide(a: u128, b: u64, expected: Wide) -> Case {
    Case::new(FunctionToTest::Mul128_64Wide)
        .args(a, u128::from(b))
        .expect_wide(expected)
}

pub fn mul_128_64_wide_reference(a: u128, b: u64) -> Case {
    mul_128_64_wide(a, b, a.mul_wide(u128::from(b)))
}

// 7. calculate_normalizer_base_64

/// `is_b_u128` is a boolean flag indicating whether the divisor `b` requires the full 128-bit width
/// (its upper 64 bits are non-zero) or actually fits within 64 bits (its upper 64 bits are zero).
pub fn calculate_normalizer_base_64(b: u128, is_b_u128: bool, expected: u64) -> Case {
    Case::new(FunctionToTest::CalculateNormalizerBase64)
        .args(0, b)
        .expect(u128::from(expected))
        .flag(is_b_u128)
}

pub fn calculate_normalizer_base_64_reference(b: u128, is_b_u128: bool) -> Case {
    let expected = normalizer_reference(b, is_b_u128)
        .unwrap_or_else(|| panic!("{b:#x} has no normalizer with is_b_u128 = {is_b_u128}"));

    calculate_normalizer_base_64(b, is_b_u128, expected)
}

/// `expected` is the normalizer of the selected word without the guards, so only a guard can
/// reject: for a zero word there is none, and `0` is only a placeholder.
pub fn calculate_normalizer_base_64_unguarded(b: u128, is_b_u128: bool) -> Case {
    let (high, low) = b.halves();
    let word = if is_b_u128 { high } else { low };

    calculate_normalizer_base_64(b, is_b_u128, normalizer_of(word).unwrap_or(0))
}

// 8. estimate_quotient_digit_base_64

/// The digit of `u / v` for a three-digit `u = (u2, u1, u0)` and a normalized two-digit
/// `v = (v1, v0)`. The contract reads `u2` from `first_arg`, `(u1, u0)` from `second_arg` and
/// `(v1, v0)` from `second_expected`.
///
/// Creates a case for computing a single 64-bit quotient digit during multi-precision long
/// division (Knuth's Algorithm D) in base $2^{64}$.
pub fn estimate_quotient_digit_base_64(
    (u2, u1, u0): (u64, u64, u64),
    (v1, v0): (u64, u64),
    expected: u64,
) -> Case {
    Case::new(FunctionToTest::EstimateQuotientDigitBase64)
        .args(u128::from(u2), join(u1, u0))
        .second(join(v1, v0))
        .expect(u128::from(expected))
}

pub fn estimate_quotient_digit_base_64_reference(u: (u64, u64, u64), v: (u64, u64)) -> Case {
    estimate_quotient_digit_base_64(u, v, quotient_digit_reference(u, v))
}

// 9. div_mod_128_64

pub fn div_mod_128_64(a: u128, b: u64, (quotient, remainder): (u128, u64)) -> Case {
    Case::new(FunctionToTest::DivMod128_64)
        .args(a, u128::from(b))
        .expect(quotient)
        .second(u128::from(remainder))
}

pub fn div_mod_128_64_reference(a: u128, b: u64) -> Case {
    let b_wide = u128::from(b);

    div_mod_128_64(a, b, (a / b_wide, (a % b_wide) as u64))
}

/// There is no divisor guard: `jet::div_mod_64` divides by zero, and only the assert on a zero
/// word in `calculate_normalizer_base_64` rejects. The result without it is not defined and
/// `(0, 0)` is only a placeholder.
pub fn div_mod_128_64_by_zero(a: u128) -> Case {
    div_mod_128_64(a, 0, (0, 0))
}

// 10. div_mod_128

pub fn div_mod_128(a: u128, b: u128, (quotient, remainder): Wide) -> Case {
    Case::new(FunctionToTest::DivMod128)
        .args(a, b)
        .expect(quotient)
        .second(remainder)
}

pub fn div_mod_128_reference(a: u128, b: u128) -> Case {
    div_mod_128(a, b, (a / b, a % b))
}

/// `div_mod_128` asserts a non-zero divisor before dividing, so the result without that guard
/// is not defined and `(0, 0)` is only a placeholder.
pub fn div_mod_128_by_zero(a: u128) -> Case {
    div_mod_128(a, 0, (0, 0))
}

/// `a + b + carry` and whether it overflows.
pub fn add_reference(carry: bool, a: u128, b: u128) -> Flagged {
    let (sum, first) = a.overflowing_add(b);
    let (sum, second) = sum.overflowing_add(u128::from(carry));

    (first || second, sum)
}

/// `a - b - borrow` and whether it underflows.
pub fn sub_reference(borrow: bool, a: u128, b: u128) -> Flagged {
    let (difference, first) = a.overflowing_sub(b);
    let (difference, second) = difference.overflowing_sub(u128::from(borrow));

    (first || second, difference)
}

/// `ceil(2^63 / word)` for the word `is_b_u128` selects, or `None` where the function asserts.
pub fn normalizer_reference(b: u128, is_b_u128: bool) -> Option<u64> {
    match b.halves() {
        (high, _) if is_b_u128 => normalizer_of(high),
        (0, low) => normalizer_of(low),
        _ => None,
    }
}

fn normalizer_of(word: u64) -> Option<u64> {
    (word != 0).then(|| NORMALIZED.div_ceil(word))
}

/// The whole quotient `u / v`, which is a digit only if `(u2, u1) < v`.
///
/// Computes the single base `2^64` quotient digit of `u / v` (Knuth's Algorithm D) for a
/// three-limb dividend `u = (u2, u1, u0)` and a normalized two-limb divisor `v = (v1, v0)`.
pub fn quotient_digit_reference((u2, u1, u0): (u64, u64, u64), (v1, v0): (u64, u64)) -> u64 {
    let u = (U256::from(u2) << 128) | U256::from(join(u1, u0));

    (u / U256::from(join(v1, v0))).as_u64()
}

pub fn join(high: u64, low: u64) -> u128 {
    (u128::from(high) << 64) | u128::from(low)
}
