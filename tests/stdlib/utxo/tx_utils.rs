use std::str::FromStr;

use simplex::simplicityhl::elements::bitcoin::PublicKey;
use simplex::simplicityhl::elements::confidential::{
    Asset, AssetBlindingFactor, Value, ValueBlindingFactor,
};
use simplex::simplicityhl::elements::secp256k1_zkp::Secp256k1;
use simplex::simplicityhl::elements::{AssetId, OutPoint, Script, TxOut, TxOutSecrets, Txid};
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, UTXO};

use crate::common::unit::blinded_output;
use crate::common::utxo_helper::decode_point;

pub const PROGRAM: u32 = 0;
/// An explicit input and an explicit output.
pub const EXPLICIT: u32 = 1;
/// A confidential input and a confidential output.
pub const CONFIDENTIAL: u32 = 2;
/// The first input index that does not exist.
pub const INPUT_COUNT: u32 = INPUTS.len() as u32;
/// The first output index that does not exist.
pub const OUTPUT_COUNT: u32 = OUTPUTS.len() as u32;
/// An index that never exists.
pub const MISSING: u32 = u32::MAX;

/// The inputs of [`reference_tx`] by index; [`PROGRAM`] is in the representation it is given.
const INPUTS: [Repr; 5] = [
    Repr::Explicit,
    Repr::Explicit,
    Repr::Confidential,
    Repr::ConfidentialAmount,
    Repr::ConfidentialAsset,
];

/// The outputs of [`reference_tx`] by index.
const OUTPUTS: [Repr; 3] = [Repr::Explicit, Repr::Explicit, Repr::Confidential];

/// Each input and output takes its asset, amount, script and outpoint from its own tag: the
/// input tags start here, and the output tags far enough above them that no two entries share
/// a tag.
const INPUT_TAG: u8 = 0x10;
const OUTPUT_TAG: u8 = 0x20;

/// The amounts inputs and outputs add their tag to.
const INPUT_AMOUNT: u64 = 1_000;
const OUTPUT_AMOUNT: u64 = 2_000;

const OP_1: u8 = 0x51;
const OP_2: u8 = 0x52;

/// Default blinding key, for outputs the unit runner blinds.
const BLINDING_KEY: &str = "0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexType {
    Input,
    Output,
}

impl IndexType {
    pub fn from_is_input(is_input: bool) -> Self {
        if is_input {
            IndexType::Input
        } else {
            IndexType::Output
        }
    }

    pub fn is_input(self) -> bool {
        self == IndexType::Input
    }

    pub fn other(self) -> Self {
        Self::from_is_input(!self.is_input())
    }

    /// The first input or output index of [`reference_tx`] that does not exist.
    pub fn count(self) -> u32 {
        match self {
            IndexType::Input => INPUT_COUNT,
            IndexType::Output => OUTPUT_COUNT,
        }
    }

    /// The input or output indices of `reference_tx(Repr::Explicit)` in one of `reprs`.
    pub fn indices(self, reprs: &[Repr]) -> Vec<u32> {
        (0..)
            .zip(self.layout())
            .filter(|(_, repr)| reprs.contains(repr))
            .map(|(index, _)| index)
            .collect()
    }

    fn layout(self) -> &'static [Repr] {
        match self {
            IndexType::Input => &INPUTS,
            IndexType::Output => &OUTPUTS,
        }
    }
}

/// How an input or output carries its asset and amount. Outputs are only explicit or
/// confidential.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Repr {
    Explicit,
    Confidential,
    ConfidentialAmount,
    ConfidentialAsset,
}

impl Repr {
    pub const ALL: [Repr; 4] = [
        Repr::Explicit,
        Repr::Confidential,
        Repr::ConfidentialAmount,
        Repr::ConfidentialAsset,
    ];

    fn blinds_asset(self) -> bool {
        matches!(self, Repr::Confidential | Repr::ConfidentialAsset)
    }

    fn blinds_amount(self) -> bool {
        matches!(self, Repr::Confidential | Repr::ConfidentialAmount)
    }
}

/// One transaction laid out as [`INPUTS`] and [`OUTPUTS`] describe, whose input [`PROGRAM`]
/// is in the representation `program`.
pub fn reference_tx(program: Repr) -> FinalTransaction {
    let mut tx = FinalTransaction::new();

    for (index, repr) in (0..).zip(INPUTS) {
        let repr = if index == PROGRAM { program } else { repr };

        tx.add_input(input(repr, INPUT_TAG + index as u8), None);
    }

    for (index, repr) in (0..).zip(OUTPUTS) {
        tx.add_output(output(repr, OUTPUT_TAG + index));
    }

    tx
}

/// SHA256 of the script at `index`. Input [`PROGRAM`] gets the program's script when it runs.
pub fn script_hash(tx: &FinalTransaction, index_type: IndexType, index: u32) -> [u8; 32] {
    txout(tx, index_type, index)
        .script_pubkey
        .wscript_hash()
        .to_byte_array()
}

/// What the transaction jets see at `index`, with outputs blinded as the unit runner blinds
/// them.
pub fn txout(tx: &FinalTransaction, index_type: IndexType, index: u32) -> TxOut {
    let index = usize::try_from(index).expect("a small index");

    match index_type {
        IndexType::Input => tx.inputs()[index].partial_input.witness_utxo.clone(),
        IndexType::Output => {
            let output = &tx.outputs()[index];
            let mut txout = TxOut::new_fee(output.amount, output.asset);
            txout.script_pubkey = output.script_pubkey.clone();

            if output.blinding_key.is_some() {
                (txout.asset, txout.value) = blinded_output(output, index);
            }

            txout
        }
    }
}

/// Panics when the amount of `txout` is confidential.
pub fn explicit_amount(txout: &TxOut) -> u64 {
    txout.value.explicit().expect("an explicit amount")
}

/// `(parity, x)` of the amount commitment. Panics when the amount of `txout` is explicit.
pub fn confidential_amount(txout: &TxOut) -> (u8, [u8; 32]) {
    let commitment = txout.value.commitment().expect("a confidential amount");

    decode_point(commitment.serialize())
}

/// Panics when the asset of `txout` is confidential.
pub fn explicit_asset_id(txout: &TxOut) -> [u8; 32] {
    txout
        .asset
        .explicit()
        .expect("an explicit asset")
        .to_byte_array()
}

/// `(parity, x)` of the asset generator. Panics when the asset of `txout` is explicit.
pub fn confidential_asset_id(txout: &TxOut) -> (u8, [u8; 32]) {
    let generator = txout.asset.commitment().expect("a confidential asset");

    decode_point(generator.serialize())
}

/// An asset whose bytes are not all equal, so that a byte order mistake shows.
fn asset_id(tag: u8) -> AssetId {
    AssetId::from_byte_array(std::array::from_fn(|i| tag ^ i as u8))
}

fn input(repr: Repr, tag: u8) -> PartialInput {
    let secp = Secp256k1::new();
    let asset = asset_id(tag);
    let amount = INPUT_AMOUNT + u64::from(tag);

    let asset_bf = if repr.blinds_asset() {
        AssetBlindingFactor::from_slice(&[tag; 32]).expect("a valid factor")
    } else {
        AssetBlindingFactor::zero()
    };

    let value_bf = if repr.blinds_amount() {
        ValueBlindingFactor::from_slice(&[!tag; 32]).expect("a valid factor")
    } else {
        ValueBlindingFactor::zero()
    };

    let mut utxo = UTXO::explicit(
        OutPoint::new(Txid::from_byte_array([tag; 32]), 0),
        Script::from(vec![OP_1, tag]),
        amount,
        asset,
    );

    if repr.blinds_asset() {
        utxo.txout.asset = Asset::new_confidential(&secp, asset, asset_bf);
    }

    if repr.blinds_amount() {
        utxo.txout.value =
            Value::new_confidential_from_assetid(&secp, amount, asset, value_bf, asset_bf);
    }

    if repr != Repr::Explicit {
        utxo.secrets = Some(TxOutSecrets::new(asset, asset_bf, amount, value_bf));
    }

    PartialInput::new(utxo)
}

fn output(repr: Repr, tag: u8) -> PartialOutput {
    let output = PartialOutput::new(
        Script::from(vec![OP_2, tag]),
        OUTPUT_AMOUNT + u64::from(tag),
        asset_id(tag),
    );

    if repr == Repr::Confidential {
        output.with_blinding_key(blinding_key())
    } else {
        output
    }
}

fn blinding_key() -> PublicKey {
    PublicKey::from_str(BLINDING_KEY).expect("a valid public key")
}

#[test]
fn reference_tx_layout() {
    for program in Repr::ALL {
        let tx = reference_tx(program);

        assert_eq!(tx.inputs().len(), INPUT_COUNT as usize);
        assert_eq!(tx.outputs().len(), OUTPUT_COUNT as usize);

        for index_type in [IndexType::Input, IndexType::Output] {
            for (index, &repr) in (0..).zip(index_type.layout()) {
                let repr = if index_type.is_input() && index == PROGRAM {
                    program
                } else {
                    repr
                };
                let txout = txout(&tx, index_type, index);

                assert_eq!(
                    txout.asset.is_explicit(),
                    !repr.blinds_asset(),
                    "{index_type:?} {index}"
                );
                assert_eq!(
                    txout.value.is_explicit(),
                    !repr.blinds_amount(),
                    "{index_type:?} {index}"
                );
            }
        }

        for index in 0..OUTPUT_COUNT {
            let input = txout(&tx, IndexType::Input, index);
            let output = txout(&tx, IndexType::Output, index);

            assert_ne!(input.script_pubkey, output.script_pubkey);
            assert_ne!(input.asset, output.asset);
            assert_ne!(input.value, output.value);
        }
    }
}
