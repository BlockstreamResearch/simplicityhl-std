use simplex::simplicityhl::elements::AssetEntropy;
use simplex::simplicityhl::elements::AssetId;
use simplex::simplicityhl::elements::OutPoint;
use simplex::simplicityhl::elements::Txid;
use simplex::transaction::UTXO;

use simplex::utils;

use crate::common::core::send_explicit;

pub const DEFAULT_SEND_AMOUNT: u64 = 50;

pub fn search_utxo_by_txid(txid: &Txid, utxos: &[UTXO]) -> anyhow::Result<UTXO> {
    let outpoint = OutPoint {
        txid: *txid,
        vout: 0,
    };

    utxos
        .iter()
        .find(|utxo| utxo.outpoint == outpoint)
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("Missing utxo with id: {txid}"))
}

pub fn create_funding_utxo_for_issue(context: &simplex::TestContext) -> anyhow::Result<Txid> {
    let signer = context.get_default_signer();
    let script = signer.get_address().script_pubkey();

    send_explicit(signer, &script, DEFAULT_SEND_AMOUNT)
}

pub fn get_entropy(outpoint: OutPoint, contract_hash: [u8; 32]) -> AssetEntropy {
    utils::asset_entropy(&outpoint, contract_hash)
}
pub fn get_asset_id(entropy: AssetEntropy) -> AssetId {
    AssetId::from_entropy(entropy)
}
pub fn get_token_id(entropy: AssetEntropy) -> AssetId {
    AssetId::reissuance_token_from_entropy(entropy, false)
}

/// Decodes a 33-byte point encoding into its parity bit and x coordinate.
pub fn decode_point(data: [u8; 33]) -> (u8, [u8; 32]) {
    let mut coordinate = [0; 32];
    coordinate.copy_from_slice(&data[1..]);
    (data[0] & 1, coordinate)
}

pub mod fuzz {
    use simplex::simplicityhl::elements::confidential::{
        Asset, AssetBlindingFactor, Value, ValueBlindingFactor,
    };
    use simplex::simplicityhl::elements::secp256k1_zkp::Secp256k1;
    use simplex::simplicityhl::elements::{AssetId, OutPoint, Script, TxOutSecrets, Txid};

    use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, UTXO};
    use simplex::{FuzzMode, TestContext};

    pub const MAX_UTXO_INDEX: u32 = 20;
    pub const FUZZ_UTXO_COUNT: u32 = MAX_UTXO_INDEX + 1;

    /// Builds a balanced explicit transaction with distinct UTXOs.
    pub fn create_explicit_transaction() -> FinalTransaction {
        let mut transaction = FinalTransaction::new();

        for index in 0..FUZZ_UTXO_COUNT {
            let amount = u64::from(index + 1) * 1_000;
            let tag = index as u8 + 1;
            let asset = AssetId::from_byte_array([tag; 32]);
            let input = UTXO::explicit(
                OutPoint::new(Txid::from_byte_array([1; 32]), index),
                Script::from(vec![0x51, tag]),
                amount,
                asset,
            );
            let output = PartialOutput::new(Script::from(vec![0x52, tag]), amount, asset);

            transaction.add_input(PartialInput::new(input), None);
            transaction.add_output(output);
        }

        // Keep the transaction balanced while giving each position a different output.
        transaction.outputs_mut().reverse();
        transaction
    }

    /// Builds a balanced confidential transaction with distinct UTXOs.
    pub fn create_confidential_transaction(context: &TestContext<FuzzMode>) -> FinalTransaction {
        let mut transaction = FinalTransaction::new();
        let signer = context.get_default_signer();
        let secp = Secp256k1::new();
        let asset_blinder = AssetBlindingFactor::from_slice(&[1; 32]).unwrap();
        let value_blinder = ValueBlindingFactor::from_slice(&[2; 32]).unwrap();

        for index in 0..FUZZ_UTXO_COUNT {
            let amount = u64::from(index + 1) * 1_000;
            let tag = index as u8 + 1;
            let asset = AssetId::from_byte_array([tag; 32]);
            let mut input = UTXO::explicit(
                OutPoint::new(Txid::from_byte_array([1; 32]), index),
                Script::from(vec![0x51, tag]),
                amount,
                asset,
            );
            input.txout.asset = Asset::new_confidential(&secp, asset, asset_blinder);
            input.txout.value = Value::new_confidential_from_assetid(
                &secp,
                amount,
                asset,
                value_blinder,
                asset_blinder,
            );
            input.secrets = Some(TxOutSecrets::new(
                asset,
                asset_blinder,
                amount,
                value_blinder,
            ));
            let output = PartialOutput::new(signer.get_address().script_pubkey(), amount, asset)
                .with_blinding_key(signer.get_blinding_public_key());

            transaction.add_input(PartialInput::new(input), None);
            transaction.add_output(output);
        }

        // Keep the transaction balanced while giving each position a different output.
        transaction.outputs_mut().reverse();
        transaction
    }
}
