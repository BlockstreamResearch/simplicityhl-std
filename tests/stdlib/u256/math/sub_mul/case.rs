use primitive_types::{U256, U512};

use simplicityhl_std::artifacts::tests::u256::math::sub_mul::SubMulProgram;
use simplicityhl_std::artifacts::tests::u256::math::sub_mul::derived_sub_mul::{
    SubMulArguments, SubMulWitness,
};

use crate::common::case::DispatchCase;
use crate::common::u256_wrapper::U256Wrapper;
use crate::uint::num::{Halves, UintFuzz};

use crate::u256::support::be;

#[derive(Clone, Copy)]
enum FunctionToTest {
    Sub256Borrow = 0,
    Mul256Wide = 1,
    Mul256_64Wide = 2,
    Mul256_128Wide = 3,
    Mul512_128Wide = 4,
    Mul256_128 = 5,
}

/// A borrow beside the wrapped result.
pub type Flagged = (bool, U256);

pub const BORROW: bool = true;
pub const NO_BORROW: bool = false;

/// A 512-bit value as `(high, low)` halves.
pub type Wide = (U256, U256);

/// A 640-bit value as `(top, middle, low)`: the u128 above two u256 words.
pub type Wide640 = (u128, U256, U256);

#[derive(Clone, Debug)]
pub struct Case {
    witness: SubMulWitness,
}

impl Case {
    fn new(function: FunctionToTest, a: U256, b: U256) -> Self {
        Self {
            witness: SubMulWitness {
                function_index: function as u8,
                first_arg: be(a),
                second_arg: be(b),
                third_arg: 0,
                expected: None,
                expected_bool: false,
                second_expected: [0; 32],
                third_expected: [0; 32],
            },
        }
    }

    fn third_arg(mut self, c: u128) -> Self {
        self.witness.third_arg = c;
        self
    }

    fn expect(mut self, expected: U256) -> Self {
        self.witness.expected = Some(be(expected));
        self
    }

    fn flag(mut self, expected_bool: bool) -> Self {
        self.witness.expected_bool = expected_bool;
        self
    }

    fn second(mut self, second_expected: U256) -> Self {
        self.witness.second_expected = be(second_expected);
        self
    }

    fn third(mut self, third_expected: U256) -> Self {
        self.witness.third_expected = be(third_expected);
        self
    }

    /// Drops `expected`, which every arm `unwrap`s.
    pub fn without_expected(mut self) -> Self {
        self.witness.expected = None;
        self
    }

    fn expect_wide(self, (high, low): Wide) -> Self {
        self.expect(high).second(low)
    }
}

impl DispatchCase for Case {
    type Program = SubMulProgram;

    const PROGRAM_NAME: &'static str = "u256::math::sub_mul";

    fn arguments() -> SubMulArguments {
        SubMulArguments {}
    }

    fn program() -> SubMulProgram {
        SubMulProgram::new(Self::arguments())
    }

    fn into_witness(self) -> SubMulWitness {
        self.witness
    }
}

// 0. sub_256_borrow

pub fn sub_256_borrow(a: U256, b: U256, (borrow, difference): Flagged) -> Case {
    Case::new(FunctionToTest::Sub256Borrow, a, b)
        .expect(difference)
        .flag(borrow)
}

pub fn sub_256_borrow_reference(a: U256, b: U256) -> Case {
    sub_256_borrow(a, b, sub_reference(a, b))
}

// 1. mul_256_wide

pub fn mul_256_wide(a: U256, b: U256, expected: Wide) -> Case {
    Case::new(FunctionToTest::Mul256Wide, a, b).expect_wide(expected)
}

pub fn mul_256_wide_reference(a: U256, b: U256) -> Case {
    mul_256_wide(a, b, mul_wide(a, b))
}

// 2. mul_256_64_wide

/// The contract reads `b` from the low word of `second_arg` and the u64 high part of the
/// result from the low word of `expected`.
pub fn mul_256_64_wide(a: U256, b: u64, expected: Wide) -> Case {
    Case::new(FunctionToTest::Mul256_64Wide, a, U256::from(b)).expect_wide(expected)
}

pub fn mul_256_64_wide_reference(a: U256, b: u64) -> Case {
    mul_256_64_wide(a, b, mul_wide(a, U256::from(b)))
}

// 3. mul_256_128_wide

/// As [`mul_256_64_wide`], with u128 halves.
pub fn mul_256_128_wide(a: U256, b: u128, expected: Wide) -> Case {
    Case::new(FunctionToTest::Mul256_128Wide, a, U256::from(b)).expect_wide(expected)
}

pub fn mul_256_128_wide_reference(a: U256, b: u128) -> Case {
    mul_256_128_wide(a, b, mul_wide(a, U256::from(b)))
}

// 4. mul_512_128_wide

/// `(a_high, a_low) * c`, with the 512-bit operand in `first_arg` and `second_arg`, `c` in
/// `third_arg` and the result in `expected` (its low half), `second_expected` and
/// `third_expected`.
pub fn mul_512_128_wide((a_high, a_low): Wide, c: u128, (top, middle, low): Wide640) -> Case {
    Case::new(FunctionToTest::Mul512_128Wide, a_high, a_low)
        .third_arg(c)
        .expect(U256::from(top))
        .second(middle)
        .third(low)
}

pub fn mul_512_128_wide_reference(a: Wide, c: u128) -> Case {
    mul_512_128_wide(a, c, mul_512_128_reference(a, c))
}

// 5. mul_256_128

pub fn mul_256_128(a: U256, b: u128, expected: U256) -> Case {
    Case::new(FunctionToTest::Mul256_128, a, U256::from(b)).expect(expected)
}

pub fn mul_256_128_reference(a: U256, b: u128) -> Case {
    let (high, low) = mul_wide(a, U256::from(b));
    assert!(high.is_zero(), "{a:#x} * {b:#x} overflows");

    mul_256_128(a, b, low)
}

/// `expected` is the low half of the product, what the function returns without its overflow
/// guard: only the guard can reject.
pub fn mul_256_128_unguarded(a: U256, b: u128) -> Case {
    let (high, low) = mul_wide(a, U256::from(b));
    assert!(!high.is_zero(), "{a:#x} * {b:#x} fits");

    mul_256_128(a, b, low)
}

/// `a - b` and whether it underflows.
pub fn sub_reference(a: U256, b: U256) -> Flagged {
    let (difference, borrow) = a.overflowing_sub(b);

    (borrow, difference)
}

pub fn mul_wide(a: U256, b: U256) -> Wide {
    let (high, low) = U256Wrapper(a).mul_wide(U256Wrapper(b));

    (high.0, low.0)
}

pub fn mul_512_128_reference((a_high, a_low): Wide, c: u128) -> Wide640 {
    let c = U256::from(c);
    let (low_carry, low): (U256Wrapper, U256Wrapper) = a_low.full_mul(c).halves();
    let (high_top, high_low): (U256Wrapper, U256Wrapper) = a_high.full_mul(c).halves();

    let middle = U512::from(high_low.0) + U512::from(low_carry.0);
    let (middle_carry, middle): (U256Wrapper, U256Wrapper) = middle.halves();

    let top = high_top.0 + middle_carry.0;

    (top.low_u128(), middle.0, low.0)
}
