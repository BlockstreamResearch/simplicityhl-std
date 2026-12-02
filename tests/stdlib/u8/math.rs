use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use simplicityhl_std::artifacts::tests::u8::math::MathProgram as U8MathTestProgram;
use simplicityhl_std::artifacts::tests::u8::math::derived_math::{
    MathArguments as U8MathTestArguments, MathWitness as U8MathTestWitness,
};

use crate::common::case::{DispatchCase, MathCase};
use crate::common::uint::TestUint;
use crate::common::uint_fuzz::TestUintFuzz;

#[derive(Clone, Debug)]
pub struct Case {
    witness: U8MathTestWitness,
}

impl DispatchCase for Case {
    type Program = U8MathTestProgram;

    const PROGRAM_NAME: &'static str = "u8::math";

    fn arguments() -> U8MathTestArguments {
        U8MathTestArguments {}
    }

    fn into_witness(self) -> U8MathTestWitness {
        self.witness
    }
}

impl TestUint for u8 {
    type Program = U8MathTestProgram;
    type Witness = U8MathTestWitness;

    const ZERO: u8 = 0;
    const ONE: u8 = 1;
    const MAX: u8 = u8::MAX;
    const HALF_MAX: u8 = u8::MAX / 2;
    const MUL_BOUND: u8 = 1 << 4; // 2^(8/2)
    const BITS: u32 = u8::BITS;

    fn program() -> U8MathTestProgram {
        U8MathTestProgram::new(&U8MathTestArguments {})
    }

    fn witness(op: u8, a: u8, b: u8, expected: Option<u8>) -> U8MathTestWitness {
        U8MathTestWitness {
            function_index: op,
            first_arg: a,
            second_arg: b,
            expected,
        }
    }
}

impl MathCase for Case {
    type Uint = u8;

    fn new(op: u8, a: u8, b: u8, expected: Option<u8>) -> Self {
        Case {
            witness: u8::witness(op, a, b, expected),
        }
    }
}

impl TestUintFuzz for u8 {
    fn arb_any() -> BoxedStrategy<Self> {
        any::<u8>().boxed()
    }

    fn arb_non_zero() -> BoxedStrategy<Self> {
        any::<u8>().prop_map(|value| value.max(1)).boxed()
    }

    fn arb_fitting(low: Self, high: Self) -> BoxedStrategy<Self> {
        assert!(low <= high);
        (low..=high).boxed()
    }

    fn wrapped_add(self, rhs: Self) -> Self {
        self.wrapping_add(rhs)
    }

    fn wrapped_sub(self, rhs: Self) -> Self {
        self.wrapping_sub(rhs)
    }

    fn wrapped_mul(self, rhs: Self) -> Self {
        self.wrapping_mul(rhs)
    }
}

mod fuzz {
    crate::uint_fuzz_tests!(super::Case);
}

mod unit {
    crate::uint_unit_tests!(super::Case);
}
