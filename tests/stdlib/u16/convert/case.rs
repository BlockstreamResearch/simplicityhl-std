use simplicityhl_std::artifacts::tests::u16::convert::ConvertProgram as U16ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u16::convert::derived_convert::{
    ConvertArguments as U16ConvertTestArguments, ConvertWitness as U16ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U16ToU32 = 0,
    U16ToU64 = 1,
    U16ToU128 = 2,
    U16ToU256 = 3,
    SplitU16IntoU8 = 4,
    SafeU16ToU1 = 5,
    SafeU16ToU8 = 6,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U16ConvertTestWitness,
}

impl Case {
    pub fn u16_to_u32(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::U16ToU32).arg(a).expect(expected)
    }

    pub fn u16_to_u64(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::U16ToU64).arg(a).expect(expected)
    }

    pub fn u16_to_u128(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::U16ToU128).arg(a).expect(expected)
    }

    pub fn u16_to_u256(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::U16ToU256).arg(a).expect(expected)
    }

    pub fn split_u16_into_u8(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::SplitU16IntoU8)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u16_to_u1(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::SafeU16ToU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u16_to_u8(a: u16, expected: u16) -> Case {
        Case::new(FunctionToTest::SafeU16ToU8)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U16ConvertTestWitness {
                function_index: function as u8,
                first_arg: 0,
                expected: u256(0),
            },
        }
    }

    fn arg(mut self, a: u16) -> Self {
        self.witness.first_arg = a;
        self
    }

    fn expect(mut self, expected: u16) -> Self {
        self.witness.expected = u256(u128::from(expected));
        self
    }
}

impl DispatchCase for Case {
    type Program = U16ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u16::convert";

    fn arguments() -> U16ConvertTestArguments {
        U16ConvertTestArguments {}
    }

    fn into_witness(self) -> U16ConvertTestWitness {
        self.witness
    }
}

pub fn u16_to_u32_preserves(a: u16) -> Case {
    Case::u16_to_u32(a, a)
}

pub fn u16_to_u64_preserves(a: u16) -> Case {
    Case::u16_to_u64(a, a)
}

pub fn u16_to_u128_preserves(a: u16) -> Case {
    Case::u16_to_u128(a, a)
}

pub fn u16_to_u256_preserves(a: u16) -> Case {
    Case::u16_to_u256(a, a)
}

pub fn split_u16_into_u8_preserves(a: u16) -> Case {
    Case::split_u16_into_u8(a, a)
}

pub fn safe_u16_to_u1_preserves(a: u16) -> Case {
    Case::safe_u16_to_u1(a, a)
}

pub fn safe_u16_to_u8_preserves(a: u16) -> Case {
    Case::safe_u16_to_u8(a, a)
}
