use simplicityhl_std::artifacts::tests::u4::convert::ConvertProgram as U4ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u4::convert::derived_convert::{
    ConvertArguments as U4ConvertTestArguments, ConvertWitness as U4ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

pub const MAX: u8 = 15;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U4ToU8 = 0,
    U4ToU16 = 1,
    U4ToU32 = 2,
    U4ToU64 = 3,
    U4ToU128 = 4,
    U4ToU256 = 5,
    SplitU4IntoU1 = 6,
    SafeU4ToU1 = 7,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U4ConvertTestWitness,
}

impl Case {
    pub fn u4_to_u8(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU8).arg(a).expect(expected)
    }

    pub fn u4_to_u16(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU16).arg(a).expect(expected)
    }

    pub fn u4_to_u32(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU32).arg(a).expect(expected)
    }

    pub fn u4_to_u64(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU64).arg(a).expect(expected)
    }

    pub fn u4_to_u128(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU128).arg(a).expect(expected)
    }

    pub fn u4_to_u256(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U4ToU256).arg(a).expect(expected)
    }

    pub fn split_u4_into_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SplitU4IntoU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u4_to_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SafeU4ToU1)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U4ConvertTestWitness {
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
    type Program = U4ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u4::convert";

    fn arguments() -> U4ConvertTestArguments {
        U4ConvertTestArguments {}
    }

    fn into_witness(self) -> U4ConvertTestWitness {
        self.witness
    }
}

pub fn u4_to_u8_preserves(a: u8) -> Case {
    Case::u4_to_u8(a, a)
}

pub fn u4_to_u16_preserves(a: u8) -> Case {
    Case::u4_to_u16(a, a)
}

pub fn u4_to_u32_preserves(a: u8) -> Case {
    Case::u4_to_u32(a, a)
}

pub fn u4_to_u64_preserves(a: u8) -> Case {
    Case::u4_to_u64(a, a)
}

pub fn u4_to_u128_preserves(a: u8) -> Case {
    Case::u4_to_u128(a, a)
}

pub fn u4_to_u256_preserves(a: u8) -> Case {
    Case::u4_to_u256(a, a)
}

pub fn split_u4_into_u1_preserves(a: u8) -> Case {
    Case::split_u4_into_u1(a, a)
}

pub fn safe_u4_to_u1_preserves(a: u8) -> Case {
    Case::safe_u4_to_u1(a, a)
}
