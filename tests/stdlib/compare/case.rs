use simplicityhl_std::artifacts::tests::compare::CompareProgram as CompareTestProgram;
use simplicityhl_std::artifacts::tests::compare::derived_compare::{
    CompareArguments as CompareTestArguments, CompareWitness as CompareTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::confidential::{Amount1, Confidential1, TokenAmount1, explicit_amount1};

#[derive(Clone, Copy)]
enum FunctionToTest {
    EqConfidential1 = 0,
    EqAmount1 = 1,
    EqTokenAmount1 = 2,
}

pub fn eq_confidential1(a: Confidential1, b: Confidential1, expected: bool) -> Case {
    Case::new(FunctionToTest::EqConfidential1).confidential(a, b, expected)
}

pub fn eq_amount1(a: Amount1, b: Amount1, expected: bool) -> Case {
    Case::new(FunctionToTest::EqAmount1).amount(a, b, expected)
}

pub fn eq_token_amount1(a: TokenAmount1, b: TokenAmount1, expected: bool) -> Case {
    Case::new(FunctionToTest::EqTokenAmount1).amount(a, b, expected)
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: CompareTestWitness,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: CompareTestWitness {
                function_index: function as u8,
                first_confidential: (0, [0; 32]),
                second_confidential: (0, [0; 32]),
                first_amount: explicit_amount1(0),
                second_amount: explicit_amount1(0),
                expected: false,
            },
        }
    }

    fn confidential(mut self, first: Confidential1, second: Confidential1, expected: bool) -> Self {
        self.witness.first_confidential = first;
        self.witness.second_confidential = second;
        self.witness.expected = expected;
        self
    }

    fn amount(mut self, first: Amount1, second: Amount1, expected: bool) -> Self {
        self.witness.first_amount = first;
        self.witness.second_amount = second;
        self.witness.expected = expected;
        self
    }
}

impl DispatchCase for Case {
    type Program = CompareTestProgram;

    const PROGRAM_NAME: &'static str = "compare";

    fn arguments() -> CompareTestArguments {
        CompareTestArguments {}
    }

    fn into_witness(self) -> CompareTestWitness {
        self.witness
    }

    fn program() -> CompareTestProgram {
        CompareTestProgram::new(Self::arguments())
    }
}
