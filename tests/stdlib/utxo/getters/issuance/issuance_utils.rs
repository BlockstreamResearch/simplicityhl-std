use simplex::either::Either;
use simplex::simplicityhl::elements::confidential::{
    Asset, AssetBlindingFactor, Value, ValueBlindingFactor,
};
use simplex::simplicityhl::elements::secp256k1_zkp::Secp256k1;
use simplex::simplicityhl::elements::{
    AssetEntropy, AssetId, OutPoint, Script, TxOutSecrets, Txid,
};
use simplex::transaction::partial_input::IssuanceInput;
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, UTXO};

/// `Amount1` and `TokenAmount1` of the contract: `Left((parity, x))` for a confidential amount,
/// `Right(amount)` for an explicit one.
pub type Amount1 = Either<(u8, [u8; 32]), u64>;

/// The asset a new issuance issues.
pub const ISSUANCE_AMOUNT: u64 = 1_000;
/// The reissuance tokens a new issuance with a token issues.
pub const TOKEN_AMOUNT: u64 = 100;
/// The asset a reissuance issues again.
pub const REISSUANCE_AMOUNT: u64 = 5_000;

/// An index that never exists.
pub const MISSING: u32 = u32::MAX;

/// The amount of each input's own asset.
const INPUT_AMOUNT: u64 = 2_000;

/// Each input takes its asset, outpoint, script and blinding factors from its own tag.
const INPUT_TAG: u8 = 0x10;

const OP_1: u8 = 0x51;
const OP_2: u8 = 0x52;

/// The inputs of [`issuance_reference_tx`] by index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceTxInput {
    /// The input the program spends, with no issuance.
    Program,
    /// A new issuance of [`ISSUANCE_AMOUNT`] without reissuance tokens.
    Issuance,
    /// A new issuance of [`ISSUANCE_AMOUNT`] and [`TOKEN_AMOUNT`] reissuance tokens.
    IssuanceWithToken,
    /// A new issuance of [`TOKEN_AMOUNT`] reissuance tokens only.
    TokenOnly,
    /// A reissuance of [`REISSUANCE_AMOUNT`], spending a blinded reissuance token.
    Reissuance,
    /// Another input with no issuance.
    Plain,
}

impl ReferenceTxInput {
    pub const ALL: [ReferenceTxInput; 6] = [
        ReferenceTxInput::Program,
        ReferenceTxInput::Issuance,
        ReferenceTxInput::IssuanceWithToken,
        ReferenceTxInput::TokenOnly,
        ReferenceTxInput::Reissuance,
        ReferenceTxInput::Plain,
    ];

    /// The first input index that does not exist.
    pub const COUNT: u32 = Self::ALL.len() as u32;

    /// The index of this input in [`issuance_reference_tx`].
    pub fn get_idx(self) -> u32 {
        self as u32
    }

    fn tag(self) -> u8 {
        INPUT_TAG + self as u8
    }

    fn issuance_input(self) -> Option<IssuanceInput> {
        let entropy = [self.tag(); 32];

        match self {
            ReferenceTxInput::Program | ReferenceTxInput::Plain => None,
            ReferenceTxInput::Issuance => {
                Some(IssuanceInput::new_issuance(ISSUANCE_AMOUNT, 0, entropy))
            }
            ReferenceTxInput::IssuanceWithToken => Some(IssuanceInput::new_issuance(
                ISSUANCE_AMOUNT,
                TOKEN_AMOUNT,
                entropy,
            )),
            ReferenceTxInput::TokenOnly => {
                Some(IssuanceInput::new_issuance(0, TOKEN_AMOUNT, entropy))
            }
            ReferenceTxInput::Reissuance => {
                Some(IssuanceInput::new_reissuance(REISSUANCE_AMOUNT, entropy))
            }
        }
    }
}

/// What an input issues, as the issuance jets report it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Issuance {
    pub is_reissuance: bool,
    pub asset_id: [u8; 32],
    pub token_id: [u8; 32],
    pub entropy: [u8; 32],
    /// Simplex only builds explicit issuance amounts.
    pub amount: u64,
    /// Always 0 for a reissuance, which issues no reissuance tokens.
    pub token_amount: u64,
}

impl Issuance {
    pub fn amount1(self) -> Amount1 {
        Either::Right(self.amount)
    }

    pub fn token_amount1(self) -> Amount1 {
        Either::Right(self.token_amount)
    }
}

/// What input `index` of `tx` issues; `None` when it does not exist or issues nothing.
pub fn issuance(tx: &FinalTransaction, index: u32) -> Option<Issuance> {
    let input = tx.inputs().get(usize::try_from(index).ok()?)?;
    let details = input.get_issuance_details()?;

    let (is_reissuance, amount, token_amount) = match input.issuance_input.as_ref()? {
        IssuanceInput::Issuance {
            issuance_amount,
            inflation_amount,
            ..
        } => (false, *issuance_amount, *inflation_amount),
        IssuanceInput::Reissuance {
            issuance_amount, ..
        } => (true, *issuance_amount, 0),
    };

    Some(Issuance {
        is_reissuance,
        asset_id: details.asset_id.to_byte_array(),
        token_id: details.inflation_asset_id.to_byte_array(),
        entropy: details.asset_entropy.to_byte_array(),
        amount,
        token_amount,
    })
}

/// [`issuance`] of an input of [`issuance_reference_tx`] that issues something.
pub fn reference_issuance(input: ReferenceTxInput) -> Issuance {
    issuance(&issuance_reference_tx(), input.get_idx())
        .unwrap_or_else(|| panic!("{input:?} issues nothing"))
}

/// One balanced transaction laid out as [`ReferenceTxInput`] describes: every input and every
/// amount it issues has an output of its own.
pub fn issuance_reference_tx() -> FinalTransaction {
    let mut tx = FinalTransaction::new();
    let mut outputs = Vec::new();

    for input in ReferenceTxInput::ALL {
        let partial_input = partial_input(input);
        let (asset, amount) = partial_input
            .asset_and_amount()
            .expect("a known asset and amount");

        outputs.push((asset, amount));

        let Some(issuance_input) = input.issuance_input() else {
            tx.add_input(partial_input, None);
            continue;
        };

        let details = tx.add_issuance_input(partial_input, issuance_input, None);
        let issued = issuance(&tx, input.get_idx()).expect("an issuance");

        outputs.push((details.asset_id, issued.amount));
        outputs.push((details.inflation_asset_id, issued.token_amount));
    }

    for (index, (asset, amount)) in (0..).zip(outputs) {
        if amount == 0 {
            continue;
        }

        tx.add_output(PartialOutput::new(
            Script::from(vec![OP_2, index]),
            amount,
            asset,
        ));
    }

    tx
}

/// An explicit input of its own asset, except the reissuance, which spends a blinded reissuance
/// token as Elements requires.
fn partial_input(input: ReferenceTxInput) -> PartialInput {
    let tag = input.tag();
    let outpoint = OutPoint::new(Txid::from_byte_array([tag; 32]), 0);
    let script = Script::from(vec![OP_1, tag]);

    if input != ReferenceTxInput::Reissuance {
        let asset = AssetId::from_byte_array([tag; 32]);

        return PartialInput::new(UTXO::explicit(outpoint, script, INPUT_AMOUNT, asset));
    }

    let secp = Secp256k1::new();
    let entropy = AssetEntropy::from_byte_array([tag; 32]);
    let token = AssetId::reissuance_token_from_entropy(entropy, false);
    let asset_bf = AssetBlindingFactor::from_slice(&[tag; 32]).expect("a valid factor");
    let value_bf = ValueBlindingFactor::from_slice(&[!tag; 32]).expect("a valid factor");

    let mut utxo = UTXO::explicit(outpoint, script, 1, token);
    utxo.txout.asset = Asset::new_confidential(&secp, token, asset_bf);
    utxo.txout.value = Value::new_confidential_from_assetid(&secp, 1, token, value_bf, asset_bf);
    utxo.secrets = Some(TxOutSecrets::new(token, asset_bf, 1, value_bf));

    PartialInput::new(utxo)
}

#[test]
fn reference_tx_layout() {
    let tx = issuance_reference_tx();

    assert_eq!(tx.inputs().len(), ReferenceTxInput::COUNT as usize);
    assert_eq!(tx.is_balanced(), Ok(true));

    for input in ReferenceTxInput::ALL {
        let issued = issuance(&tx, input.get_idx());

        assert_eq!(
            issued.is_some(),
            input.issuance_input().is_some(),
            "{input:?}"
        );
        assert_eq!(
            issued.is_some_and(|issued| issued.is_reissuance),
            input == ReferenceTxInput::Reissuance,
            "{input:?}"
        );
    }

    assert_eq!(issuance(&tx, ReferenceTxInput::COUNT), None);
    assert_eq!(issuance(&tx, MISSING), None);
}
