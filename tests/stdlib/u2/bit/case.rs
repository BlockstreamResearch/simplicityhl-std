use simplicityhl_std::artifacts::tests::u2::bit::BitProgram as U2TestBitProgram;
use simplicityhl_std::artifacts::tests::u2::bit::derived_bit::{
    BitArguments as U2TestBitArguments, BitWitness as U2TestBitWitness,
};

use crate::common::case::DispatchCase;

pub const MAX: u8 = 3;

#[derive(Clone, Copy)]
enum FunctionToTest {
    And2 = 0,
    Or2 = 1,
    Eq2 = 2,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U2TestBitWitness,
}

impl Case {
    pub fn and_2(a: u8, b: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::And2).args(a, b).expect(expected)
    }

    pub fn expected_and_2(a: u8, b: u8) -> u8 {
        a & b
    }

    pub fn or_2(a: u8, b: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::Or2).args(a, b).expect(expected)
    }

    pub fn expected_or_2(a: u8, b: u8) -> u8 {
        a | b
    }

    pub fn eq_2(a: u8, b: u8, expected: bool) -> Case {
        Case::new(FunctionToTest::Eq2)
            .args(a, b)
            .expected_bool(expected)
    }

    pub fn expected_eq_2(a: u8, b: u8) -> bool {
        a == b
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U2TestBitWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                expected: None,
                expected_bool: false,
            },
        }
    }

    fn args(mut self, a: u8, b: u8) -> Self {
        self.witness.first_arg = a;
        self.witness.second_arg = b;
        self
    }

    fn expect(mut self, expected: u8) -> Self {
        self.witness.expected = Some(expected);
        self
    }

    fn expected_bool(mut self, expected_bool: bool) -> Self {
        self.witness.expected_bool = expected_bool;
        self
    }
}

impl DispatchCase for Case {
    type Program = U2TestBitProgram;

    const PROGRAM_NAME: &'static str = "u2::bit";

    fn arguments() -> U2TestBitArguments {
        U2TestBitArguments {}
    }

    fn into_witness(self) -> U2TestBitWitness {
        self.witness
    }
}

pub fn and_2_valid(a: u8, b: u8) -> Case {
    Case::and_2(a, b, Case::expected_and_2(a, b))
}

/// The contract `unwrap`s `expected`, so a missing one fails before the comparison.
pub fn and_2_missing_expected(a: u8, b: u8) -> Case {
    Case::new(FunctionToTest::And2).args(a, b)
}

pub fn or_2_valid(a: u8, b: u8) -> Case {
    Case::or_2(a, b, Case::expected_or_2(a, b))
}

pub fn eq_2_valid(a: u8, b: u8) -> Case {
    Case::eq_2(a, b, Case::expected_eq_2(a, b))
}
