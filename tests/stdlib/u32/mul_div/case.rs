use simplicityhl_std::artifacts::tests::u32::mul_div::MulDivProgram as U32MulDivTestProgram;
use simplicityhl_std::artifacts::tests::u32::mul_div::derived_mul_div::{
    MulDivArguments as U32MulDivTestArguments, MulDivWitness as U32MulDivTestWitness,
};

use crate::common::case::DispatchCase;

#[derive(Clone, Copy)]
enum FunctionToTest {
    MulDiv = 0,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U32MulDivTestWitness,
}

impl Case {
    pub fn mul_div(a: u32, b: u32, c: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::MulDiv)
            .args(a, b, c)
            .expect(expected)
    }

    pub fn expected_mul_div(a: u32, b: u32, c: u32) -> Option<u32> {
        let quotient = (u64::from(a) * u64::from(b)).checked_div(u64::from(c))?;

        u32::try_from(quotient).ok()
    }

    /// What `mul_div_32` returns without its overflow guard: the low half of the quotient.
    pub fn unguarded_mul_div(a: u32, b: u32, c: u32) -> u32 {
        let quotient = (u64::from(a) * u64::from(b)) / u64::from(c);

        quotient as u32
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U32MulDivTestWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                third_arg: 0,
                expected: None,
            },
        }
    }

    fn args(mut self, a: u32, b: u32, c: u32) -> Self {
        self.witness.first_arg = a;
        self.witness.second_arg = b;
        self.witness.third_arg = c;
        self
    }

    fn expect(mut self, expected: u32) -> Self {
        self.witness.expected = Some(expected);
        self
    }
}

impl DispatchCase for Case {
    type Program = U32MulDivTestProgram;

    const PROGRAM_NAME: &'static str = "u32::mul_div";

    fn arguments() -> U32MulDivTestArguments {
        U32MulDivTestArguments {}
    }

    fn into_witness(self) -> U32MulDivTestWitness {
        self.witness
    }
}

pub fn mul_div_fitting(a: u32, b: u32, c: u32) -> Case {
    let expected = Case::expected_mul_div(a, b, c).expect("the quotient fits u32");

    Case::mul_div(a, b, c, expected)
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is the
/// result without the overflow guard: only the guard can reject.
pub fn mul_div_overflows(a: u32, b: u32, c: u32) -> Case {
    Case::mul_div(a, b, c, Case::unguarded_mul_div(a, b, c))
}

/// `0` is what `jet::divide_64` returns for a zero divisor, so only the zero-divisor
/// guard can reject.
pub fn mul_div_by_zero(a: u32, b: u32) -> Case {
    Case::mul_div(a, b, 0, 0)
}
