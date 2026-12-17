use crate::common::case::DispatchCase;
use crate::uint::wrong::flip;
use primitive_types::U256;
use simplex::program::Program;
use simplicityhl_std::artifacts::tests::storage::StorageProgram as StorageTestProgram;
use simplicityhl_std::artifacts::tests::storage::derived_storage::{
    StorageArguments as StorageTestArguments, StorageWitness as StorageTestWitness,
};

/// The functions of the test program: the slot leaf of a value of each type, and the script hash of
/// a program with a single slot.
#[derive(Clone, Copy)]
enum FunctionToTest {
    U256 = 0,
    Bool = 1,
    U64 = 2,
    ScriptHashWithSingleSlot = 3,
}

/// The program holds `slot` in its only storage slot, and the witness claims a value it holds. The
/// program accepts when the slot leaf of the claimed value gives its own script hash.
#[derive(Clone, Debug)]
pub struct Case {
    witness: StorageTestWitness,
    slot: [u8; 32],
}

impl Case {
    fn new(function: FunctionToTest, slot: [u8; 32]) -> Self {
        Self {
            witness: StorageTestWitness {
                function_index: function as u8,
                u256_value: [0; 32],
                bool_value: false,
                u64_value: 0,
                tapleaf_hash: [0; 32],
                expected_hash: [0; 32],
            },
            slot,
        }
    }
}

impl DispatchCase for Case {
    type Program = StorageTestProgram;

    const PROGRAM_NAME: &'static str = "storage";

    fn configure_storage(&self, program: Program) -> Program {
        let mut program = program.with_storage_capacity(1);

        program.set_storage_at(0, self.slot);
        program
    }

    fn arguments() -> StorageTestArguments {
        StorageTestArguments {}
    }

    fn into_witness(self) -> StorageTestWitness {
        self.witness
    }
}

// 0. get_u256_slot_leaf
pub fn claim_u256(slot: [u8; 32], value: [u8; 32]) -> Case {
    let mut case = Case::new(FunctionToTest::U256, slot);
    case.witness.u256_value = value;

    case
}

// 1. get_bool_slot_leaf
pub fn claim_bool(slot: [u8; 32], value: bool) -> Case {
    let mut case = Case::new(FunctionToTest::Bool, slot);
    case.witness.bool_value = value;

    case
}

// 2. get_u64_slot_leaf
pub fn claim_u64(slot: [u8; 32], value: u64) -> Case {
    let mut case = Case::new(FunctionToTest::U64, slot);
    case.witness.u64_value = value;

    case
}

// 3. get_script_hash_with_single_slot
/// Claims that a program with `tapleaf_hash` holding `slot` has `expected_hash` as its script hash.
pub fn script_hash_with_single_slot(
    tapleaf_hash: [u8; 32],
    slot: [u8; 32],
    expected_hash: [u8; 32],
) -> Case {
    let mut case = Case::new(FunctionToTest::ScriptHashWithSingleSlot, [0; 32]);
    case.witness.tapleaf_hash = tapleaf_hash;
    case.witness.u256_value = slot;
    case.witness.expected_hash = expected_hash;

    case
}

pub fn flipped(bytes: [u8; 32], bit: u32) -> [u8; 32] {
    let num = U256::from_big_endian(&bytes);

    flip(num, bit).to_big_endian()
}

pub fn u64_slot(value: u64) -> [u8; 32] {
    let mut slot = [0; 32];
    slot[24..].copy_from_slice(&value.to_be_bytes());

    slot
}

pub fn bool_slot(value: bool) -> [u8; 32] {
    u64_slot(u64::from(value))
}
