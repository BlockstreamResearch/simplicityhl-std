use simplex::simplicityhl::elements::TxOut;

use simplicityhl_std::artifacts::tests::utxo::asserts::asset_id::AssetIdProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::asset_id::derived_asset_id::{
    AssetIdArguments, AssetIdWitness,
};

use crate::common::confidential::{Confidential1, decode_point};
use crate::utxo::asserts::blindable::case::{Blindable, FunctionToTest};
use crate::utxo::asserts::tx_utils::{IndexType, Repr};

pub enum AssetId {}

impl Blindable for AssetId {
    type Program = AssetIdProgram;
    type Explicit = [u8; 32];
    type Confidential = Confidential1;

    const PROGRAM_NAME: &'static str = "utxo::asserts::asset_id";
    const EXPLICIT: &'static [Repr] = &[Repr::Explicit, Repr::ConfidentialAmount];
    const CONFIDENTIAL: &'static [Repr] = &[Repr::Confidential, Repr::ConfidentialAsset];

    fn arguments() -> AssetIdArguments {
        AssetIdArguments {}
    }

    fn witness(function: FunctionToTest, index_type: IndexType, index: u32) -> AssetIdWitness {
        AssetIdWitness {
            function_index: function as u8,
            index,
            is_input_index: index_type.is_input(),
            expected: [0; 32],
            expected_parity: 0,
            expected_conf: [0; 32],
        }
    }

    fn function_index(witness: &AssetIdWitness) -> u8 {
        witness.function_index
    }

    fn position(witness: &mut AssetIdWitness) -> (IndexType, &mut u32) {
        (
            IndexType::from_is_input(witness.is_input_index),
            &mut witness.index,
        )
    }

    fn set_explicit(witness: &mut AssetIdWitness, expected: [u8; 32]) {
        witness.expected = expected;
    }

    fn set_confidential(witness: &mut AssetIdWitness, (parity, x): Confidential1) {
        witness.expected_parity = parity;
        witness.expected_conf = x;
    }

    fn explicit(txout: &TxOut) -> [u8; 32] {
        txout
            .asset
            .explicit()
            .expect("an explicit asset")
            .to_byte_array()
    }

    fn confidential(txout: &TxOut) -> Confidential1 {
        let generator = txout.asset.commitment().expect("a confidential asset");

        decode_point(generator.serialize())
    }
}
