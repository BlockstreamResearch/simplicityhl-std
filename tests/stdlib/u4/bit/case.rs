use simplicityhl_std::artifacts::tests::u4::bit::BitProgram as U4TestBitProgram;
use simplicityhl_std::artifacts::tests::u4::bit::derived_bit::{
    BitArguments as U4TestBitArguments, BitWitness as U4TestBitWitness,
};

use crate::common::case::DispatchCase;

pub const MAX: u8 = 15;

#[derive(Clone, Copy)]
enum FunctionToTest {
    And4 = 0,
    Or4 = 1,
    Eq4 = 2,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U4TestBitWitness,
}

impl Case {
    pub fn and_4(a: u8, b: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::And4).args(a, b).expect(expected)
    }

    pub fn expected_and_4(a: u8, b: u8) -> u8 {
        a & b
    }

    pub fn or_4(a: u8, b: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::Or4).args(a, b).expect(expected)
    }

    pub fn expected_or_4(a: u8, b: u8) -> u8 {
        a | b
    }

    pub fn eq_4(a: u8, b: u8, expected: bool) -> Case {
        Case::new(FunctionToTest::Eq4)
            .args(a, b)
            .expected_bool(expected)
    }

    pub fn expected_eq_4(a: u8, b: u8) -> bool {
        a == b
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U4TestBitWitness {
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
    type Program = U4TestBitProgram;

    const PROGRAM_NAME: &'static str = "u4::bit";

    fn arguments() -> U4TestBitArguments {
        U4TestBitArguments {}
    }

    fn into_witness(self) -> U4TestBitWitness {
        self.witness
    }
}

pub fn and_4_valid(a: u8, b: u8) -> Case {
    Case::and_4(a, b, Case::expected_and_4(a, b))
}

/// The contract `unwrap`s `expected`, so a missing one fails before the comparison.
pub fn and_4_missing_expected(a: u8, b: u8) -> Case {
    Case::new(FunctionToTest::And4).args(a, b)
}

pub fn or_4_valid(a: u8, b: u8) -> Case {
    Case::or_4(a, b, Case::expected_or_4(a, b))
}

pub fn eq_4_valid(a: u8, b: u8) -> Case {
    Case::eq_4(a, b, Case::expected_eq_4(a, b))
}
