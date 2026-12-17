use simplex::provider::SimplicityNetwork;

use simplicityhl_std::artifacts::tests::storage::StorageProgram as StorageTestProgram;
use simplicityhl_std::artifacts::tests::storage::derived_storage::StorageArguments as StorageTestArguments;

use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;
use crate::storage::case::{
    bool_slot, claim_bool, claim_u64, claim_u256, flipped, script_hash_with_single_slot, u64_slot,
};

// 0. get_u256_slot_leaf
#[test]
fn u256_slot_leaf_matches_storage() {
    let pattern: [u8; 32] = std::array::from_fn(|index| index as u8);

    for slot in [[0; 32], [0xff; 32], pattern] {
        claim_u256(slot, slot).accepts();

        for byte in [0, 31] {
            let mut other = slot;
            other[byte] ^= 1;

            claim_u256(slot, other).rejects(AssertFailed);
        }
    }
}

// 1. get_bool_slot_leaf
#[test]
fn bool_slot_leaf_matches_storage() {
    for value in [false, true] {
        claim_bool(bool_slot(value), value).accepts();
        claim_bool(bool_slot(value), !value).rejects(AssertFailed);
    }
}

// 2. get_u64_slot_leaf
#[test]
fn u64_slot_leaf_matches_storage() {
    for value in [0, 1, u64::MAX, 0x0102_0304_0506_0708] {
        let slot = u64_slot(value);

        claim_u64(slot, value).accepts();
        claim_u64(slot, value ^ 1).rejects(AssertFailed);
        claim_u64(slot, value.swap_bytes() ^ 1).rejects(AssertFailed);
    }
}

#[test]
fn u64_slot_leaf_takes_only_low_bytes_as_value() {
    let mut slot = u64_slot(7);
    slot[0] = 1;

    claim_u64(slot, 7).rejects(AssertFailed);
}

// 3. get_script_hash_with_single_slot
/// The script hash the test program has when it holds the slot.
#[test]
fn script_hash_with_single_slot_matches_holding_program() {
    let network = SimplicityNetwork::default_regtest();
    let program = StorageTestProgram::new(StorageTestArguments::default());
    let tapleaf_hash = program.get_tapleaf_hash();

    for slot in [[0; 32], [0xff; 32], u64_slot(7)] {
        let mut holding = program.clone().with_storage_capacity(1);
        holding.set_storage_at(0, slot);
        let expected_hash = holding.get_script_hash(&network);

        script_hash_with_single_slot(tapleaf_hash, slot, expected_hash).accepts();
        script_hash_with_single_slot(tapleaf_hash, flipped(slot, 0), expected_hash)
            .rejects(AssertFailed);
        script_hash_with_single_slot(flipped(tapleaf_hash, 0), slot, expected_hash)
            .rejects(AssertFailed);
    }
}
