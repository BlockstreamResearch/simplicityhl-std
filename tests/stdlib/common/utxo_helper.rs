use simplex::elements::{OutPoint, Txid, Utxo};

pub const DEFAULT_SEND_AMOUNT: u64 = 50;

pub fn search_utxo_by_txid(txid: &Txid, utxos: &[Utxo]) -> anyhow::Result<Utxo> {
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
