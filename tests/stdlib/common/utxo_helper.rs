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
