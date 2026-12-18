use primitive_types::U256;

use simplicityhl_std::artifacts::tests::u256::math::add::AddProgram;
use simplicityhl_std::artifacts::tests::u256::math::add::derived_add::{AddArguments, AddWitness};

use crate::common::case::DispatchCase;

use crate::u256::support::be;

#[derive(Clone, Copy)]
enum FunctionToTest {
    Add256Carry = 0,
    Add256_128Carry = 1,
    FullAdd256 = 2,
}

/// A carry beside the wrapped result.
pub type Flagged = (bool, U256);

pub const CARRY: bool = true;
pub const NO_CARRY: bool = false;

#[derive(Clone, Debug)]
pub struct Case {
    witness: AddWitness,
}

impl Case {
    fn new(function: FunctionToTest, a: U256, b: U256, (carry, sum): Flagged) -> Self {
        Self {
            witness: AddWitness {
                function_index: function as u8,
                first_arg: be(a),
                second_arg: be(b),
                third_arg: false,
                expected: Some(be(sum)),
                expected_bool: carry,
            },
        }
    }

    /// `third_arg`: the input carry of `full_add_256`.
    fn carry_in(mut self, carry: bool) -> Self {
        self.witness.third_arg = carry;
        self
    }

    /// Drops `expected`, which every arm `unwrap`s.
    pub fn without_expected(mut self) -> Self {
        self.witness.expected = None;
        self
    }
}

impl DispatchCase for Case {
    type Program = AddProgram;

    const PROGRAM_NAME: &'static str = "u256::math::add";

    fn arguments() -> AddArguments {
        AddArguments {}
    }

    fn program() -> AddProgram {
        AddProgram::new(Self::arguments())
    }

    fn into_witness(self) -> AddWitness {
        self.witness
    }
}

// 0. add_256_carry

pub fn add_256_carry(a: U256, b: U256, expected: Flagged) -> Case {
    Case::new(FunctionToTest::Add256Carry, a, b, expected)
}

pub fn add_256_carry_reference(a: U256, b: U256) -> Case {
    add_256_carry(a, b, add_reference(NO_CARRY, a, b))
}

// 1. add_256_128_carry

/// The contract reads `b` from the low half of `second_arg`.
pub fn add_256_128_carry(a: U256, b: u128, expected: Flagged) -> Case {
    Case::new(FunctionToTest::Add256_128Carry, a, U256::from(b), expected)
}

pub fn add_256_128_carry_reference(a: U256, b: u128) -> Case {
    add_256_128_carry(a, b, add_reference(NO_CARRY, a, U256::from(b)))
}

// 2. full_add_256

pub fn full_add_256(carry: bool, a: U256, b: U256, expected: Flagged) -> Case {
    Case::new(FunctionToTest::FullAdd256, a, b, expected).carry_in(carry)
}

pub fn full_add_256_reference(carry: bool, a: U256, b: U256) -> Case {
    full_add_256(carry, a, b, add_reference(carry, a, b))
}

/// `a + b + carry` and whether it overflows.
pub fn add_reference(carry: bool, a: U256, b: U256) -> Flagged {
    let (sum, first) = a.overflowing_add(b);
    let (sum, second) = sum.overflowing_add(U256::from(u8::from(carry)));

    (first || second, sum)
}
