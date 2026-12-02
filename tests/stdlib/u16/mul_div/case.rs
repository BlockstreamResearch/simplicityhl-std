use simplicityhl_std::artifacts::tests::u16::mul_div::MulDivProgram as U16MulDivTestProgram;
use simplicityhl_std::artifacts::tests::u16::mul_div::derived_mul_div::{
    MulDivArguments as U16MulDivTestArguments, MulDivWitness as U16MulDivTestWitness,
};

use crate::common::case::DispatchCase;

#[derive(Clone, Copy)]
enum FunctionToTest {
    MulDiv = 0,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U16MulDivTestWitness,
}

impl Case {
    pub fn mul_div(a: u16, b: u16, c: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::MulDiv)
            .args(a, b, c)
            .expect(expected)
    }

    pub fn expected_mul_div(a: u16, b: u16, c: u16) -> Option<u16> {
        let quotient = (u32::from(a) * u32::from(b)).checked_div(u32::from(c))?;

        u16::try_from(quotient).ok()
    }

    /// What `mul_div_16` returns without its overflow guard: the low half of the quotient.
    pub fn unguarded_mul_div(a: u16, b: u16, c: u16) -> u16 {
        let quotient = (u32::from(a) * u32::from(b)) / u32::from(c);

        quotient as u16
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U16MulDivTestWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                third_arg: 0,
                expected: None,
            },
        }
    }

    fn args(mut self, a: u16, b: u16, c: u16) -> Self {
        self.witness.first_arg = a;
        self.witness.second_arg = b;
        self.witness.third_arg = c;
        self
    }

    fn expect(mut self, expected: u16) -> Self {
        self.witness.expected = Some(expected);
        self
    }
}

impl DispatchCase for Case {
    type Program = U16MulDivTestProgram;

    const PROGRAM_NAME: &'static str = "u16::mul_div";

    fn arguments() -> U16MulDivTestArguments {
        U16MulDivTestArguments {}
    }

    fn into_witness(self) -> U16MulDivTestWitness {
        self.witness
    }
}

pub fn mul_div_fitting(a: u16, b: u16, c: u16) -> Case {
    let expected = Case::expected_mul_div(a, b, c).expect("the quotient fits u16");

    Case::mul_div(a, b, c, expected)
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is the
/// result without the overflow guard: only the guard can reject.
pub fn mul_div_overflows(a: u16, b: u16, c: u16) -> Case {
    Case::mul_div(a, b, c, Case::unguarded_mul_div(a, b, c))
}

/// `0` is what `jet::divide_32` returns for a zero divisor, so only the zero-divisor
/// guard can reject.
pub fn mul_div_by_zero(a: u16, b: u16) -> Case {
    Case::mul_div(a, b, 0, 0)
}
