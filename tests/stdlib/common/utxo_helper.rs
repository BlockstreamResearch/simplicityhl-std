use primitive_types::U256;
use rand::Rng;

use simplex::either::Either;
use simplex::program::Program;

use simplex::simplicityhl::elements::AssetEntropy;
use simplex::simplicityhl::elements::AssetId;
use simplex::simplicityhl::elements::OutPoint;
use simplex::simplicityhl::elements::Script;
use simplex::simplicityhl::elements::Txid;
use simplex::simplicityhl::elements::pset::serialize::Serialize;
use simplex::transaction::UTXO;

use simplex::utils;

use crate::common::core::IssuanceParams;
use crate::common::core::tweak_script;
use crate::common::core::{send_blinded, send_explicit, send_issued};
use crate::common::helper::generate_u256;
pub const DEFAULT_SEND_AMOUNT: u64 = 50;

/// The funding transaction holds around 10^16 satoshis, so 10_000 is used
/// as the limit to ensure there are enough satoshis for all the inputs and outputs.
pub fn random_expected_amount() -> u64 {
    rand::thread_rng().gen_range(100..=10_000)
}

pub struct ConfidentialAssetId {
    pub parity_bit: u8,
    pub asset_id: [u8; 32],
}
pub struct ConfidentialAmount {
    pub parity_bit: u8,
    pub amount: [u8; 32],
}

pub type ConfidentialAsset = (ConfidentialAssetId, ConfidentialAmount);

pub type Confidential1 = (u8, [u8; 32]);
pub type Amount1 = Either<Confidential1, u64>;

pub fn create_utxos(
    context: &simplex::TestContext,
    index: u32,
    is_explicit: bool,
    is_input: bool,
    expected_amount: u64,
    last_script: &Script,
    program: impl AsRef<Program>,
) -> anyhow::Result<(UTXO, Vec<Txid>)> {
    let signer = context.get_default_signer();
    let pubkey_script = &signer.get_address().script_pubkey();
    let program_script = &program.as_ref().get_script_pubkey(context.get_network());

    let mut txids = Vec::new();

    for i in 0..=index {
        let script = if i == 0 {
            program_script
        } else if i == index {
            last_script
        } else {
            pubkey_script
        };

        let mut amount_to_send = match index == i {
            true => expected_amount,
            false => DEFAULT_SEND_AMOUNT,
        };
        // while testing an input amount, input utxo has `amount` and output has `amount - 1`;
        // if an output amount is tested, input utxo has `amount + 1` and output has `amount`.
        if !is_input {
            amount_to_send += 1;
        }

        if index == i && !is_explicit {
            txids.push(send_blinded(
                signer,
                script,
                amount_to_send,
                context.get_network().policy_asset(),
            )?)
        } else {
            txids.push(send_explicit(signer, script, amount_to_send)?);
        }
    }

    let script = match index == 0 {
        true => program_script,
        false => last_script,
    };

    let utxos = context
        .get_default_provider()
        .fetch_scripthash_utxos(script)?;

    let last_utxo = search_utxo_by_txid(txids.last().unwrap(), &utxos)?;

    Ok((last_utxo, txids))
}

pub fn create_utxos_and_return_conf_assets(
    context: &simplex::TestContext,
    index: u32,
    is_explicit: bool,
    is_input: bool,
    expected_amount: u64,
    program: impl AsRef<Program>,
) -> anyhow::Result<(Option<ConfidentialAsset>, Vec<Txid>)> {
    let signer = context.get_default_signer();
    let last_script = &signer.get_address().script_pubkey();

    let (last_utxo, txids) = create_utxos(
        context,
        index,
        is_explicit,
        is_input,
        expected_amount,
        last_script,
        program,
    )?;

    match is_explicit {
        true => Ok((None, txids)),
        false => Ok((Some(get_asset_id_amount_from_conf_utxo(last_utxo)?), txids)),
    }
}

pub fn create_utxos_and_return_script_hash(
    context: &simplex::TestContext,
    index: u32,
    is_input: bool,
    last_script: &Script,
    program: impl AsRef<Program>,
) -> anyhow::Result<([u8; 32], Vec<Txid>)> {
    let (last_utxo, txids) = create_utxos(
        context,
        index,
        true,
        is_input,
        DEFAULT_SEND_AMOUNT,
        last_script,
        program,
    )?;

    // when testing an input amount, we expect the actual script;
    // the output script is tweaked to differ from the input script
    let script = match is_input {
        true => last_utxo.txout.script_pubkey,
        false => tweak_script(&last_utxo.txout.script_pubkey),
    };

    let hash = script.wscript_hash();

    Ok((hash.to_byte_array(), txids))
}

pub fn create_utxos_with_new_asset(
    context: &simplex::TestContext,
    index: u32,
    is_input: bool,
    expected_amount: u64,
    program: impl AsRef<Program>,
) -> anyhow::Result<([u8; 32], Vec<Txid>)> {
    let signer = context.get_default_signer();
    let pubkey_script = &signer.get_address().script_pubkey();
    let program_script = &program.as_ref().get_script_pubkey(context.get_network());

    let mut txids = Vec::new();
    let mut new_asset = None::<AssetId>;

    for i in 0..=index {
        let script = match i == 0 {
            true => program_script,
            false => pubkey_script,
        };
        let mut amount_to_send = match index == i {
            true => expected_amount,
            false => DEFAULT_SEND_AMOUNT,
        };
        // same convention as in `create_utxos`
        if !is_input {
            amount_to_send += 1;
        }

        if index == i {
            let (txid, issued) = send_issued(
                context,
                script,
                &IssuanceParams {
                    funding_txid: None,
                    issuance_amount: amount_to_send,
                    token_amount: 0,
                    contract_hash: rand::random(),
                },
            )?;
            txids.push(txid);
            new_asset = Some(issued.asset_id);
        } else {
            txids.push(send_explicit(signer, script, amount_to_send)?);
        }
    }

    Ok((new_asset.unwrap().to_byte_array(), txids))
}

fn get_asset_id_amount_from_conf_utxo(conf_utxo: UTXO) -> anyhow::Result<ConfidentialAsset> {
    let confidential_asset = conf_utxo.txout.asset.serialize(); // 0x0a | 0x0b
    let confidential_amount = conf_utxo.txout.value.serialize(); // 0x08 | 0x09

    // 0x0a = 00001010 & 1 = 0
    // 0x0b = 00001011 & 1 = 1
    // 0x08 = 00001000 & 1 = 0
    // 0x09 = 00001001 & 1 = 1
    let asset_parity_bit = confidential_asset[0] & 1;
    let amount_parity_bit = confidential_amount[0] & 1;

    let asset_id: [u8; 32] = confidential_asset[1..33].try_into()?;
    let amount: [u8; 32] = confidential_amount[1..33].try_into()?;

    Ok((
        ConfidentialAssetId {
            parity_bit: asset_parity_bit,
            asset_id,
        },
        ConfidentialAmount {
            parity_bit: amount_parity_bit,
            amount,
        },
    ))
}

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

pub fn generate_different_amounts() -> (u64, u64) {
    let some_u = random_expected_amount();
    let mut other_u = random_expected_amount();

    while other_u == some_u {
        other_u = random_expected_amount();
    }

    (some_u, other_u)
}

pub fn generate_random_confidential() -> Confidential1 {
    let parity_bit = rand::thread_rng().gen_range(0..=1);
    let asset = generate_u256(U256::zero(), U256::MAX).to_big_endian();

    (parity_bit, asset)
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
