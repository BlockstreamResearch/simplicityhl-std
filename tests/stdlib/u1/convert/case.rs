use simplicityhl_std::artifacts::tests::u1::convert::ConvertProgram as U1ConvertTestProgram;
use simplicityhl_std::artifacts::tests::u1::convert::derived_convert::{
    ConvertArguments as U1ConvertTestArguments, ConvertWitness as U1ConvertTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::numerics::u256;

#[derive(Clone, Copy)]
enum FunctionToTest {
    U1ToU8 = 0,
    U1ToU16 = 1,
    U1ToU32 = 2,
    U1ToU64 = 3,
    U1ToU128 = 4,
    U1ToU256 = 5,
    U1ToBool = 6,
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: U1ConvertTestWitness,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: U1ConvertTestWitness {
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
    type Program = U1ConvertTestProgram;

    const PROGRAM_NAME: &'static str = "u1::convert";

    fn arguments() -> U1ConvertTestArguments {
        U1ConvertTestArguments {}
    }

    fn into_witness(self) -> U1ConvertTestWitness {
        self.witness
    }
}

pub fn u1_to_u8(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU8).arg(a).expect(expected)
}

pub fn u1_to_u8_preserves(a: u8) -> Case {
    u1_to_u8(a, a)
}

pub fn u1_to_u16(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU16).arg(a).expect(expected)
}

pub fn u1_to_u16_preserves(a: u8) -> Case {
    u1_to_u16(a, a)
}

pub fn u1_to_u32(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU32).arg(a).expect(expected)
}

pub fn u1_to_u32_preserves(a: u8) -> Case {
    u1_to_u32(a, a)
}

pub fn u1_to_u64(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU64).arg(a).expect(expected)
}

pub fn u1_to_u64_preserves(a: u8) -> Case {
    u1_to_u64(a, a)
}

pub fn u1_to_u128(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU128).arg(a).expect(expected)
}

pub fn u1_to_u128_preserves(a: u8) -> Case {
    u1_to_u128(a, a)
}

pub fn u1_to_u256(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToU256).arg(a).expect(expected)
}

pub fn u1_to_u256_preserves(a: u8) -> Case {
    u1_to_u256(a, a)
}

pub fn u1_to_bool(a: u8, expected: u8) -> Case {
    Case::new(FunctionToTest::U1ToBool).arg(a).expect(expected)
}

pub fn u1_to_bool_preserves(a: u8) -> Case {
    u1_to_bool(a, a)
}
