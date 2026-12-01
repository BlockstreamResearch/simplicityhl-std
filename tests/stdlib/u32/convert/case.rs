use simplicityhl_std::artifacts::tests::u32::convert::ConvertProgram as U32ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u32::convert::derived_convert::{
    ConvertArguments as U32ConvertTestArguments, ConvertWitness as U32ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U32ToU64 = 0,
    U32ToU128 = 1,
    U32ToU256 = 2,
    SplitU32IntoU8 = 3,
    SplitU32IntoU16 = 4,
    SafeU32ToU1 = 5,
    SafeU32ToU8 = 6,
    SafeU32ToU16 = 7,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U32ConvertTestWitness,
}

impl Case {
    pub fn u32_to_u64(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::U32ToU64).arg(a).expect(expected)
    }

    pub fn u32_to_u128(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::U32ToU128).arg(a).expect(expected)
    }

    pub fn u32_to_u256(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::U32ToU256).arg(a).expect(expected)
    }

    pub fn split_u32_into_u8(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::SplitU32IntoU8)
            .arg(a)
            .expect(expected)
    }

    pub fn split_u32_into_u16(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::SplitU32IntoU16)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u32_to_u1(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::SafeU32ToU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u32_to_u8(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::SafeU32ToU8)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u32_to_u16(a: u32, expected: u32) -> Case {
        Case::new(FunctionToTest::SafeU32ToU16)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U32ConvertTestWitness {
                function_index: function as u8,
                first_arg: 0,
                expected: u256(0),
            },
        }
    }

    fn arg(mut self, a: u32) -> Self {
        self.witness.first_arg = a;
        self
    }

    fn expect(mut self, expected: u32) -> Self {
        self.witness.expected = u256(u128::from(expected));
        self
    }
}

impl DispatchCase for Case {
    type Program = U32ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u32::convert";

    fn arguments() -> U32ConvertTestArguments {
        U32ConvertTestArguments {}
    }

    fn into_witness(self) -> U32ConvertTestWitness {
        self.witness
    }
}

pub fn u32_to_u64_preserves(a: u32) -> Case {
    Case::u32_to_u64(a, a)
}

pub fn u32_to_u128_preserves(a: u32) -> Case {
    Case::u32_to_u128(a, a)
}

pub fn u32_to_u256_preserves(a: u32) -> Case {
    Case::u32_to_u256(a, a)
}

pub fn split_u32_into_u8_preserves(a: u32) -> Case {
    Case::split_u32_into_u8(a, a)
}

pub fn split_u32_into_u16_preserves(a: u32) -> Case {
    Case::split_u32_into_u16(a, a)
}

pub fn safe_u32_to_u1_preserves(a: u32) -> Case {
    Case::safe_u32_to_u1(a, a)
}

pub fn safe_u32_to_u8_preserves(a: u32) -> Case {
    Case::safe_u32_to_u8(a, a)
}

pub fn safe_u32_to_u16_preserves(a: u32) -> Case {
    Case::safe_u32_to_u16(a, a)
}
