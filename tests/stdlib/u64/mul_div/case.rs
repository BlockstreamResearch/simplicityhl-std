use simplicityhl_std::artifacts::tests::u64::mul_div::MulDivProgram as U64MulDivTestProgram;
use simplicityhl_std::artifacts::tests::u64::mul_div::derived_mul_div::{
    MulDivArguments as U64MulDivTestArguments, MulDivWitness as U64MulDivTestWitness,
};

use crate::common::case::DispatchCase;

#[derive(Clone, Copy)]
enum FunctionToTest {
    MulDiv = 0,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U64MulDivTestWitness,
}

impl Case {
    pub fn mul_div(a: u64, b: u64, c: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::MulDiv)
            .args(a, b, c)
            .expect(expected)
    }

    pub fn expected_mul_div(a: u64, b: u64, c: u64) -> Option<u64> {
        let quotient = (u128::from(a) * u128::from(b)).checked_div(u128::from(c))?;

        u64::try_from(quotient).ok()
    }

    /// What `mul_div_64` returns without its overflow guard: the low half of the quotient.
    pub fn unguarded_mul_div(a: u64, b: u64, c: u64) -> u64 {
        let quotient = (u128::from(a) * u128::from(b)) / u128::from(c);

        quotient as u64
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U64MulDivTestWitness {
                function_index: function as u8,
                first_arg: 0,
                second_arg: 0,
                third_arg: 0,
                expected: None,
            },
        }
    }

    fn args(mut self, a: u64, b: u64, c: u64) -> Self {
        self.witness.first_arg = a;
        self.witness.second_arg = b;
        self.witness.third_arg = c;
        self
    }

    fn expect(mut self, expected: u64) -> Self {
        self.witness.expected = Some(expected);
        self
    }
}

impl DispatchCase for Case {
    type Program = U64MulDivTestProgram;

    const PROGRAM_NAME: &'static str = "u64::mul_div";

    fn arguments() -> U64MulDivTestArguments {
        U64MulDivTestArguments {}
    }

    fn into_witness(self) -> U64MulDivTestWitness {
        self.witness
    }
}

pub fn mul_div_fitting(a: u64, b: u64, c: u64) -> Case {
    let expected = Case::expected_mul_div(a, b, c).expect("the quotient fits u64");

    Case::mul_div(a, b, c, expected)
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is the
/// result without the overflow guard: only the guard can reject.
pub fn mul_div_overflows(a: u64, b: u64, c: u64) -> Case {
    Case::mul_div(a, b, c, Case::unguarded_mul_div(a, b, c))
}

/// `div_mod_128` asserts a non-zero divisor before dividing, so the result without that
/// guard is not defined and `0` is only a placeholder.
pub fn mul_div_by_zero(a: u64, b: u64) -> Case {
    Case::mul_div(a, b, 0, 0)
}
