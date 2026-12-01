use simplicityhl_std::artifacts::tests::u64::convert::ConvertProgram as U64ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u64::convert::derived_convert::{
    ConvertArguments as U64ConvertTestArguments, ConvertWitness as U64ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U64ToU128 = 0,
    U64ToU256 = 1,
    SplitU64IntoU8 = 2,
    SplitU64IntoU16 = 3,
    SplitU64IntoU32 = 4,
    SafeU64ToU1 = 5,
    SafeU64ToU8 = 6,
    SafeU64ToU16 = 7,
    SafeU64ToU32 = 8,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U64ConvertTestWitness,
}

impl Case {
    pub fn u64_to_u128(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::U64ToU128).arg(a).expect(expected)
    }

    pub fn u64_to_u256(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::U64ToU256).arg(a).expect(expected)
    }

    pub fn split_u64_into_u8(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SplitU64IntoU8)
            .arg(a)
            .expect(expected)
    }

    pub fn split_u64_into_u16(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SplitU64IntoU16)
            .arg(a)
            .expect(expected)
    }

    pub fn split_u64_into_u32(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SplitU64IntoU32)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u64_to_u1(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SafeU64ToU1)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u64_to_u8(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SafeU64ToU8)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u64_to_u16(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SafeU64ToU16)
            .arg(a)
            .expect(expected)
    }

    pub fn safe_u64_to_u32(a: u64, expected: u64) -> Case {
        Case::new(FunctionToTest::SafeU64ToU32)
            .arg(a)
            .expect(expected)
    }

    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U64ConvertTestWitness {
                function_index: function as u8,
                first_arg: 0,
                expected: u256(0),
            },
        }
    }

    fn arg(mut self, a: u64) -> Self {
        self.witness.first_arg = a;
        self
    }

    fn expect(mut self, expected: u64) -> Self {
        self.witness.expected = u256(u128::from(expected));
        self
    }
}

impl DispatchCase for Case {
    type Program = U64ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u64::convert";

    fn arguments() -> U64ConvertTestArguments {
        U64ConvertTestArguments {}
    }

    fn into_witness(self) -> U64ConvertTestWitness {
        self.witness
    }
}

pub fn u64_to_u128_preserves(a: u64) -> Case {
    Case::u64_to_u128(a, a)
}

pub fn u64_to_u256_preserves(a: u64) -> Case {
    Case::u64_to_u256(a, a)
}

pub fn split_u64_into_u8_preserves(a: u64) -> Case {
    Case::split_u64_into_u8(a, a)
}

pub fn split_u64_into_u16_preserves(a: u64) -> Case {
    Case::split_u64_into_u16(a, a)
}

pub fn split_u64_into_u32_preserves(a: u64) -> Case {
    Case::split_u64_into_u32(a, a)
}

pub fn safe_u64_to_u1_preserves(a: u64) -> Case {
    Case::safe_u64_to_u1(a, a)
}

pub fn safe_u64_to_u8_preserves(a: u64) -> Case {
    Case::safe_u64_to_u8(a, a)
}

pub fn safe_u64_to_u16_preserves(a: u64) -> Case {
    Case::safe_u64_to_u16(a, a)
}

pub fn safe_u64_to_u32_preserves(a: u64) -> Case {
    Case::safe_u64_to_u32(a, a)
}
