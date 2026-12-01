use simplicityhl_std::artifacts::tests::u8::convert::ConvertProgram as U8ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u8::convert::derived_convert::{
    ConvertArguments as U8ConvertTestArguments, ConvertWitness as U8ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U8ToU16 = 0,
    U8ToU32 = 1,
    U8ToU64 = 2,
    U8ToU128 = 3,
    U8ToU256 = 4,
    SplitU8IntoU1 = 5,
    SafeU8ToU1 = 6,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U8ConvertTestWitness,
}

impl Case {
    pub fn u8_to_u16(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U8ToU16).arg(a).expect(expected)
    }

    pub fn u8_to_u32(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U8ToU32).arg(a).expect(expected)
    }

    pub fn u8_to_u64(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U8ToU64).arg(a).expect(expected)
    }

    pub fn u8_to_u128(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U8ToU128).arg(a).expect(expected)
    }

    pub fn u8_to_u256(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::U8ToU256).arg(a).expect(expected)
    }

    pub fn split_u8_into_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SplitU8IntoU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u8_to_u1(a: u8, expected: u8) -> Case {
        Case::new(FunctionToTest::SafeU8ToU1)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U8ConvertTestWitness {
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
    type Program = U8ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u8::convert";

    fn arguments() -> U8ConvertTestArguments {
        U8ConvertTestArguments {}
    }

    fn into_witness(self) -> U8ConvertTestWitness {
        self.witness
    }
}

pub fn u8_to_u16_preserves(a: u8) -> Case {
    Case::u8_to_u16(a, a)
}

pub fn u8_to_u32_preserves(a: u8) -> Case {
    Case::u8_to_u32(a, a)
}

pub fn u8_to_u64_preserves(a: u8) -> Case {
    Case::u8_to_u64(a, a)
}

pub fn u8_to_u128_preserves(a: u8) -> Case {
    Case::u8_to_u128(a, a)
}

pub fn u8_to_u256_preserves(a: u8) -> Case {
    Case::u8_to_u256(a, a)
}

pub fn split_u8_into_u1_preserves(a: u8) -> Case {
    Case::split_u8_into_u1(a, a)
}

pub fn safe_u8_to_u1_preserves(a: u8) -> Case {
    Case::safe_u8_to_u1(a, a)
}
