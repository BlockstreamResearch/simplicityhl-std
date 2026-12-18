use primitive_types::U256;

use simplicityhl_std::artifacts::tests::u256::math::div::DivProgram;
use simplicityhl_std::artifacts::tests::u256::math::div::derived_div::{DivArguments, DivWitness};

use crate::common::case::DispatchCase;
use crate::uint::num::Halves;

use crate::u256::support::be;

/// A u128 word in base 2^128 is "normalized" when its most significant bit (bit 127) is `1`.
pub const NORMALIZED: u128 = 1 << 127;

#[derive(Clone, Copy)]
enum FunctionToTest {
    CalculateNormalizerBase128 = 0,
    DivMod256_64 = 1,
    AlgorithmD256_128 = 2,
    DivMod256_128 = 3,
    DivMod256 = 4,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: DivWitness,
}

impl Case {
    fn new(function: FunctionToTest, a: U256, b: U256) -> Self {
        Self {
            witness: DivWitness {
                function_index: function as u8,
                first_arg: be(a),
                second_arg: be(b),
                expected: None,
                second_expected: [0; 32],
            },
        }
    }

    /// The quotient (or the normalizer) in `expected`, the remainder in `second_expected`.
    fn expect(mut self, quotient: U256, remainder: U256) -> Self {
        self.witness.expected = Some(be(quotient));
        self.witness.second_expected = be(remainder);
        self
    }

    /// Drops `expected`, which every arm `unwrap`s.
    pub fn without_expected(mut self) -> Self {
        self.witness.expected = None;
        self
    }
}

impl DispatchCase for Case {
    type Program = DivProgram;

    const PROGRAM_NAME: &'static str = "u256::math::div";

    fn arguments() -> DivArguments {
        DivArguments {}
    }

    fn program() -> DivProgram {
        DivProgram::new(Self::arguments())
    }

    fn into_witness(self) -> DivWitness {
        self.witness
    }
}

// 0. calculate_normalizer_base_128

/// The contract reads the normalizer from the low half of `expected`.
pub fn calculate_normalizer_base_128(b: U256, expected: u128) -> Case {
    Case::new(FunctionToTest::CalculateNormalizerBase128, b, U256::zero())
        .expect(U256::from(expected), U256::zero())
}

pub fn calculate_normalizer_base_128_reference(b: U256) -> Case {
    let expected = normalizer_reference(b)
        .unwrap_or_else(|| panic!("{b:#x} has no normalizer: its high half is zero"));

    calculate_normalizer_base_128(b, expected)
}

/// The function asserts a non-zero high half before dividing, so for a zero one there is no
/// result and `0` is only a placeholder.
pub fn calculate_normalizer_base_128_unguarded(b: U256) -> Case {
    calculate_normalizer_base_128(b, normalizer_reference(b).unwrap_or(0))
}

// 1. div_mod_256_64

/// The contract reads `b` and the remainder from the low words of `second_arg` and
/// `second_expected`.
pub fn div_mod_256_64(a: U256, b: u64, (quotient, remainder): (U256, u64)) -> Case {
    Case::new(FunctionToTest::DivMod256_64, a, U256::from(b))
        .expect(quotient, U256::from(remainder))
}

pub fn div_mod_256_64_reference(a: U256, b: u64) -> Case {
    let (quotient, remainder) = a.div_mod(U256::from(b));

    div_mod_256_64(a, b, (quotient, remainder.low_u64()))
}

/// See [`div_mod_256_by_zero`].
pub fn div_mod_256_64_by_zero(a: U256) -> Case {
    div_mod_256_64(a, 0, (U256::zero(), 0))
}

// 2. algorithm_d_256_128

/// As [`div_mod_256_128`]; the function requires `b > u64::MAX`.
pub fn algorithm_d_256_128(a: U256, b: u128, expected: (U256, u128)) -> Case {
    Case::new(FunctionToTest::AlgorithmD256_128, a, U256::from(b)).expect_u128(expected)
}

pub fn algorithm_d_256_128_reference(a: U256, b: u128) -> Case {
    assert!(b > u128::from(u64::MAX), "{b:#x} fits in a word");

    algorithm_d_256_128(a, b, div_mod_u128(a, b))
}

/// `expected` is the true result, so only the divisor-width guard can reject. For a zero
/// divisor, `(0, 0)` is only a placeholder.
pub fn algorithm_d_256_128_unguarded(a: U256, b: u128) -> Case {
    let expected = if b == 0 {
        (U256::zero(), 0)
    } else {
        div_mod_u128(a, b)
    };

    algorithm_d_256_128(a, b, expected)
}

// 3. div_mod_256_128

/// The contract reads `b` and the remainder from the low halves of `second_arg` and
/// `second_expected`.
pub fn div_mod_256_128(a: U256, b: u128, expected: (U256, u128)) -> Case {
    Case::new(FunctionToTest::DivMod256_128, a, U256::from(b)).expect_u128(expected)
}

pub fn div_mod_256_128_reference(a: U256, b: u128) -> Case {
    div_mod_256_128(a, b, div_mod_u128(a, b))
}

/// See [`div_mod_256_by_zero`].
pub fn div_mod_256_128_by_zero(a: U256) -> Case {
    div_mod_256_128(a, 0, (U256::zero(), 0))
}

// 4. div_mod_256

pub fn div_mod_256(a: U256, b: U256, (quotient, remainder): (U256, U256)) -> Case {
    Case::new(FunctionToTest::DivMod256, a, b).expect(quotient, remainder)
}

pub fn div_mod_256_reference(a: U256, b: U256) -> Case {
    div_mod_256(a, b, a.div_mod(b))
}

/// The divisor guard asserts before dividing, so the result without it is not defined and
/// `(0, 0)` is only a placeholder.
pub fn div_mod_256_by_zero(a: U256) -> Case {
    div_mod_256(a, U256::zero(), (U256::zero(), U256::zero()))
}

impl Case {
    fn expect_u128(self, (quotient, remainder): (U256, u128)) -> Self {
        self.expect(quotient, U256::from(remainder))
    }
}

/// `ceil(2^127 / b_high)`, or `None` where the function asserts.
pub fn normalizer_reference(b: U256) -> Option<u128> {
    match b.halves() {
        (0, _) => None,
        (high, _) => Some(NORMALIZED.div_ceil(high)),
    }
}

pub fn div_mod_u128(a: U256, b: u128) -> (U256, u128) {
    let (quotient, remainder) = a.div_mod(U256::from(b));

    (quotient, remainder.low_u128())
}
