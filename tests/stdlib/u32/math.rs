use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use simplicityhl_std::artifacts::tests::u32::math::MathProgram as U32MathTestProgram;
use simplicityhl_std::artifacts::tests::u32::math::derived_math::{
    MathArguments as U32MathTestArguments, MathWitness as U32MathTestWitness,
};

use crate::common::case::{DispatchCase, MathCase};
use crate::common::uint::TestUint;
use crate::common::uint_fuzz::TestUintFuzz;

#[derive(Clone, Debug)]
pub struct Case {
    witness: U32MathTestWitness,
}

impl DispatchCase for Case {
    type Program = U32MathTestProgram;

    const PROGRAM_NAME: &'static str = "u32::math";

    fn arguments() -> U32MathTestArguments {
        U32MathTestArguments {}
    }

    fn into_witness(self) -> U32MathTestWitness {
        self.witness
    }
}

impl TestUint for u32 {
    type Program = U32MathTestProgram;
    type Witness = U32MathTestWitness;

    const ZERO: u32 = 0;
    const ONE: u32 = 1;
    const MAX: u32 = u32::MAX;
    const HALF_MAX: u32 = u32::MAX / 2;
    const MUL_BOUND: u32 = 1 << 16; // 2^(32/2)
    const BITS: u32 = u32::BITS;

    fn program() -> U32MathTestProgram {
        U32MathTestProgram::new(&U32MathTestArguments {})
    }

    fn witness(op: u8, a: u32, b: u32, expected: Option<u32>) -> U32MathTestWitness {
        U32MathTestWitness {
            function_index: op,
            first_arg: a,
            second_arg: b,
            expected,
        }
    }
}

impl MathCase for Case {
    type Uint = u32;

    fn new(op: u8, a: u32, b: u32, expected: Option<u32>) -> Self {
        Case {
            witness: u32::witness(op, a, b, expected),
        }
    }
}

impl TestUintFuzz for u32 {
    fn arb_any() -> BoxedStrategy<Self> {
        any::<u32>().boxed()
    }

    fn arb_non_zero() -> BoxedStrategy<Self> {
        any::<u32>().prop_map(|value| value.max(1)).boxed()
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
