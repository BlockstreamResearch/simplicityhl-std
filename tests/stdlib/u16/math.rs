use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use simplicityhl_std::artifacts::tests::u16::math::MathProgram as U16MathTestProgram;
use simplicityhl_std::artifacts::tests::u16::math::derived_math::{
    MathArguments as U16MathTestArguments, MathWitness as U16MathTestWitness,
};

use crate::common::case::{DispatchCase, MathCase};
use crate::common::uint::TestUint;
use crate::common::uint_fuzz::TestUintFuzz;

#[derive(Clone, Debug)]
pub struct Case {
    witness: U16MathTestWitness,
}

impl DispatchCase for Case {
    type Program = U16MathTestProgram;

    const PROGRAM_NAME: &'static str = "u16::math";

    fn arguments() -> U16MathTestArguments {
        U16MathTestArguments {}
    }

    fn into_witness(self) -> U16MathTestWitness {
        self.witness
    }
}

impl TestUint for u16 {
    type Program = U16MathTestProgram;
    type Witness = U16MathTestWitness;

    const ZERO: u16 = 0;
    const ONE: u16 = 1;
    const MAX: u16 = u16::MAX;
    const HALF_MAX: u16 = u16::MAX / 2;
    const MUL_BOUND: u16 = 1 << 8; // 2^(16/2)
    const BITS: u32 = u16::BITS;

    fn program() -> U16MathTestProgram {
        U16MathTestProgram::new(&U16MathTestArguments {})
    }

    fn witness(op: u8, a: u16, b: u16, expected: Option<u16>) -> U16MathTestWitness {
        U16MathTestWitness {
            function_index: op,
            first_arg: a,
            second_arg: b,
            expected,
        }
    }
}

impl MathCase for Case {
    type Uint = u16;

    fn new(op: u8, a: u16, b: u16, expected: Option<u16>) -> Self {
        Case {
            witness: u16::witness(op, a, b, expected),
        }
    }
}

impl TestUintFuzz for u16 {
    fn arb_any() -> BoxedStrategy<Self> {
        any::<u16>().boxed()
    }

    fn arb_non_zero() -> BoxedStrategy<Self> {
        any::<u16>().prop_map(|value| value.max(1)).boxed()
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
