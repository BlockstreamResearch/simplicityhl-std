use simplicityhl_std::artifacts::tests::u8::mul_div::MulDivProgram as U8MulDivTestProgram;
use simplicityhl_std::artifacts::tests::u8::mul_div::derived_mul_div::{
    MulDivArguments as U8MulDivTestArguments, MulDivWitness as U8MulDivTestWitness,
};

use crate::common::case::DispatchCase;

#[derive(Clone, Copy)]
enum FunctionToTest {
    MulDiv = 0,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U8MulDivTestWitness,
}

impl Case {
    pub fn mul_div(a: u8, b: u8, c: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::MulDiv)
            .args(a, b, c)
            .expect(expected)
    }

    pub fn expected_mul_div(a: u8, b: u8, c: u8) -> Option<u8> {
        let quotient = (u16::from(a) * u16::from(b)).checked_div(u16::from(c))?;

        u8::try_from(quotient).ok()
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U8MulDivTestWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                third_arg: 0,
                expected: None,
            },
        }
    }

    fn args(mut self, a: u8, b: u8, c: u8) -> Self {
        self.witness.first_arg = a;
        self.witness.second_arg = b;
        self.witness.third_arg = c;
        self
    }

    fn expect(mut self, expected: u8) -> Self {
        self.witness.expected = Some(expected);
        self
    }
}

impl DispatchCase for Case {
    type Program = U8MulDivTestProgram;

    const PROGRAM_NAME: &'static str = "u8::mul_div";

    fn arguments() -> U8MulDivTestArguments {
        U8MulDivTestArguments {}
    }

    fn into_witness(self) -> U8MulDivTestWitness {
        self.witness
    }
}

pub fn mul_div_fitting(a: u8, b: u8, c: u8) -> Case {
    let expected = Case::expected_mul_div(a, b, c).expect("the quotient fits u8");

    Case::mul_div(a, b, c, expected)
}

pub fn mul_div_fails(a: u8, b: u8, c: u8) -> Case {
    Case::mul_div(a, b, c, 0)
}
