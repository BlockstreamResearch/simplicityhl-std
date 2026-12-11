use simplex::simplicityhl::elements::TxOut;

use simplicityhl_std::artifacts::tests::utxo::asserts::asset_id_with_amount::AssetIdWithAmountProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::asset_id_with_amount::derived_asset_id_with_amount::{
    AssetIdWithAmountArguments, AssetIdWithAmountWitness,
};

use crate::common::confidential::Confidential1;
use crate::utxo::asserts::amount::case::Amount;
use crate::utxo::asserts::asset_id::case::AssetId;
use crate::utxo::asserts::blindable::case::{Blindable, FunctionToTest};
use crate::utxo::asserts::tx_utils::{IndexType, Repr};

pub enum AssetIdWithAmount {}

impl Blindable for AssetIdWithAmount {
    type Program = AssetIdWithAmountProgram;

    /// `(asset ID, amount)`.
    type Explicit = ([u8; 32], u64);

    /// `(asset commitment, amount commitment)`.
    type Confidential = (Confidential1, Confidential1);

    const PROGRAM_NAME: &'static str = "utxo::asserts::asset_id_with_amount";

    // An input with an explicit asset and a confidential amount, or the other way round, is in neither.
    const EXPLICIT: &'static [Repr] = &[Repr::Explicit];
    const CONFIDENTIAL: &'static [Repr] = &[Repr::Confidential];

    fn arguments() -> AssetIdWithAmountArguments {
        AssetIdWithAmountArguments {}
    }

    fn witness(
        function: FunctionToTest,
        index_type: IndexType,
        index: u32,
    ) -> AssetIdWithAmountWitness {
        AssetIdWithAmountWitness {
            function_index: function as u8,
            index,
            is_input_index: index_type.is_input(),
            expected_asset: [0; 32],
            expected_asset_parity: 0,
            expected_conf_asset: [0; 32],
            expected_amount: 0,
            expected_amount_parity: 0,
            expected_conf_amount: [0; 32],
        }
    }

    fn function_index(witness: &AssetIdWithAmountWitness) -> u8 {
        witness.function_index
    }

    fn position(witness: &mut AssetIdWithAmountWitness) -> (IndexType, &mut u32) {
        (
            IndexType::from_is_input(witness.is_input_index),
            &mut witness.index,
        )
    }

    fn set_explicit(witness: &mut AssetIdWithAmountWitness, (asset, amount): Self::Explicit) {
        witness.expected_asset = asset;
        witness.expected_amount = amount;
    }

    fn set_confidential(
        witness: &mut AssetIdWithAmountWitness,
        (asset, amount): Self::Confidential,
    ) {
        (witness.expected_asset_parity, witness.expected_conf_asset) = asset;
        (witness.expected_amount_parity, witness.expected_conf_amount) = amount;
    }

    fn explicit(txout: &TxOut) -> Self::Explicit {
        (AssetId::explicit(txout), Amount::explicit(txout))
    }

    fn confidential(txout: &TxOut) -> Self::Confidential {
        (AssetId::confidential(txout), Amount::confidential(txout))
    }
}
