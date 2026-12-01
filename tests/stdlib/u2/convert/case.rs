use simplicityhl_std::artifacts::tests::u2::convert::ConvertProgram as U2ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u2::convert::derived_convert::{
    ConvertArguments as U2ConvertTestArguments, ConvertWitness as U2ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

pub const MAX: u8 = 3;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U2ToU8 = 0,
    U2ToU16 = 1,
    U2ToU32 = 2,
    U2ToU64 = 3,
    U2ToU128 = 4,
    U2ToU256 = 5,
    SplitU2IntoU1 = 6,
    SafeU2ToU1 = 7,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U2ConvertTestWitness,
}

impl Case {
    pub fn u2_to_u8(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU8).arg(a).expect(expected)
    }

    pub fn u2_to_u16(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU16).arg(a).expect(expected)
    }

    pub fn u2_to_u32(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU32).arg(a).expect(expected)
    }

    pub fn u2_to_u64(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU64).arg(a).expect(expected)
    }

    pub fn u2_to_u128(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU128).arg(a).expect(expected)
    }

    pub fn u2_to_u256(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U2ToU256).arg(a).expect(expected)
    }

    pub fn split_u2_into_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SplitU2IntoU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u2_to_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SafeU2ToU1)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U2ConvertTestWitness {
                function_index: function as u8,
                first_arg: 0,
                expected: u256(0),
            },
        }
    }

    fn arg(mut self, a: u8) -> Self {
        self.witness.first_arg = a;
        self
    }

    fn expect(mut self, expected: u8) -> Self {
        self.witness.expected = u256(u128::from(expected));
        self
    }
}

impl DispatchCase for Case {
    type Program = U2ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u2::convert";

    fn arguments() -> U2ConvertTestArguments {
        U2ConvertTestArguments {}
    }

    fn into_witness(self) -> U2ConvertTestWitness {
        self.witness
    }
}

pub fn u2_to_u8_preserves(a: u8) -> Case {
    Case::u2_to_u8(a, a)
}

pub fn u2_to_u16_preserves(a: u8) -> Case {
    Case::u2_to_u16(a, a)
}

pub fn u2_to_u32_preserves(a: u8) -> Case {
    Case::u2_to_u32(a, a)
}

pub fn u2_to_u64_preserves(a: u8) -> Case {
    Case::u2_to_u64(a, a)
}

pub fn u2_to_u128_preserves(a: u8) -> Case {
    Case::u2_to_u128(a, a)
}

pub fn u2_to_u256_preserves(a: u8) -> Case {
    Case::u2_to_u256(a, a)
}

pub fn split_u2_into_u1_preserves(a: u8) -> Case {
    Case::split_u2_into_u1(a, a)
}

pub fn safe_u2_to_u1_preserves(a: u8) -> Case {
    Case::safe_u2_to_u1(a, a)
}
