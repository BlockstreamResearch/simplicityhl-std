use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use simplicityhl_std::artifacts::tests::u64::math::MathProgram as U64MathTestProgram;
use simplicityhl_std::artifacts::tests::u64::math::derived_math::{
    MathArguments as U64MathTestArguments, MathWitness as U64MathTestWitness,
};

use crate::common::case::{DispatchCase, MathCase};
use crate::common::uint::TestUint;
use crate::common::uint_fuzz::TestUintFuzz;

#[derive(Clone, Debug)]
pub struct Case {
    witness: U64MathTestWitness,
}

impl DispatchCase for Case {
    type Program = U64MathTestProgram;

    const PROGRAM_NAME: &'static str = "u64::math";

    fn arguments() -> U64MathTestArguments {
        U64MathTestArguments {}
    }

    fn into_witness(self) -> U64MathTestWitness {
        self.witness
    }
}

impl TestUint for u64 {
    type Program = U64MathTestProgram;
    type Witness = U64MathTestWitness;

    const ZERO: u64 = 0;
    const ONE: u64 = 1;
    const MAX: u64 = u64::MAX;
    const HALF_MAX: u64 = u64::MAX / 2;
    const MUL_BOUND: u64 = 1 << 32; // 2^(64/2)
    const BITS: u32 = u64::BITS;

    fn program() -> U64MathTestProgram {
        U64MathTestProgram::new(&U64MathTestArguments {})
    }

    fn witness(op: u8, a: u64, b: u64, expected: Option<u64>) -> U64MathTestWitness {
        U64MathTestWitness {
            function_index: op,
            first_arg: a,
            second_arg: b,
            expected,
        }
    }
}

impl MathCase for Case {
    type Uint = u64;

    fn new(op: u8, a: u64, b: u64, expected: Option<u64>) -> Self {
        Case {
            witness: u64::witness(op, a, b, expected),
        }
    }
}

impl TestUintFuzz for u64 {
    fn arb_any() -> BoxedStrategy<Self> {
        any::<u64>().boxed()
    }

    fn arb_non_zero() -> BoxedStrategy<Self> {
        any::<u64>().prop_map(|value| value.max(1)).boxed()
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
