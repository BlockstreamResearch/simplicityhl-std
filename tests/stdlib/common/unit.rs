use simplex::program::{Program, ProgramError, ProgramTrait};
use simplex::provider::SimplicityNetwork;
use simplex::simplicityhl::elements::confidential::{
    Asset, AssetBlindingFactor, Value, ValueBlindingFactor,
};
use simplex::simplicityhl::elements::pset::PartiallySignedTransaction;
use simplex::simplicityhl::elements::{OutPoint, Script, Txid};
use simplex::simplicityhl::simplicity::bit_machine::ExecutionError;
use simplex::simplicityhl::{WitnessValues, elements};
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, ProgramInput, UTXO};

use crate::common::confidential::blind;
use crate::common::core::Expect;
use crate::common::numerics::U256;

const AMOUNT: u64 = 1_000;
const OP_PUSHNUM_1: elements::opcodes::All = elements::opcodes::all::OP_PUSHNUM_1;

/// The input the program of a unit transaction spends.
pub const SPENT_INPUT: usize = 0;

/// The transaction a unit case runs in, with the settings [`FinalTransaction`] cannot express.
#[derive(Clone, Debug, Default)]
pub struct UnitTx {
    /// `None` runs the case in [`default_tx`].
    tx: Option<FinalTransaction>,
    /// Set on the PSET, because [`FinalTransaction`] always builds version 2.
    version: Option<u32>,
}

impl UnitTx {
    /// Runs the case as a transaction of `version`.
    pub fn with_version(mut self, version: u32) -> Self {
        self.version = Some(version);
        self
    }
}

impl From<Option<FinalTransaction>> for UnitTx {
    fn from(tx: Option<FinalTransaction>) -> Self {
        Self { tx, version: None }
    }
}

impl From<FinalTransaction> for UnitTx {
    fn from(tx: FinalTransaction) -> Self {
        Some(tx).into()
    }
}

pub fn run(
    program: &Program,
    witness: impl Into<WitnessValues>,
    tx: impl Into<UnitTx>,
) -> Result<(), ProgramError> {
    let network = SimplicityNetwork::default_regtest();
    let witness = witness.into();

    let UnitTx { tx, version } = tx.into();

    let ft = unit_transaction(program, witness.clone(), tx, network);
    let (mut pst, _) = ft
        .extract_pst()
        .expect("every confidential input of a unit transaction carries its secrets");

    commit_blinded_outputs(&ft, &mut pst);

    if let Some(version) = version {
        pst.global.tx_data.version = version;
    }

    program
        .execute(&pst, &witness, SPENT_INPUT, &network)
        .map(|_| ())
}

/// The transaction a case runs in when it gives none: [`default_input`] spent whole into one
/// output.
pub fn default_tx() -> FinalTransaction {
    let mut ft = FinalTransaction::new();

    ft.add_input(default_input(), None);
    ft.add_output(PartialOutput::new(
        Script::from(vec![OP_PUSHNUM_1.into_u8()]),
        AMOUNT,
        SimplicityNetwork::default_regtest().policy_asset(),
    ));

    ft
}

/// An explicit input of the policy asset, for a transaction that has none.
fn default_input() -> PartialInput {
    PartialInput::new(UTXO::explicit(
        OutPoint::new(Txid::from_byte_array([0xf0; 32]), 0),
        Script::new(),
        AMOUNT,
        SimplicityNetwork::default_regtest().policy_asset(),
    ))
}

/// The blinding factors the unit runner commits output `index` with, when it has a blinding key.
fn output_blinding_factors(index: usize) -> (AssetBlindingFactor, ValueBlindingFactor) {
    let tag = u8::try_from(index).expect("a unit transaction has few outputs") + 1;

    (
        AssetBlindingFactor::from_slice(&[tag; 32]).expect("a valid asset blinding factor"),
        ValueBlindingFactor::from_slice(&[tag | 0x80; 32]).expect("a valid value blinding factor"),
    )
}

/// The asset and amount commitments of output `index` that has a blinding key, as the unit
/// runner makes them: with [`output_blinding_factors`], so a test can know them in advance.
pub fn blinded_output(output: &PartialOutput, index: usize) -> (Asset, Value) {
    let (asset_bf, value_bf) = output_blinding_factors(index);

    blind(output.asset, output.amount, asset_bf, value_bf)
}

/// Replaces the explicit asset and amount of every output that has a blinding key with
/// [`blinded_output`]. The program only reads the commitments, so no proofs are needed.
fn commit_blinded_outputs(ft: &FinalTransaction, pst: &mut PartiallySignedTransaction) {
    for (index, (output, pst_output)) in ft.outputs().iter().zip(pst.outputs_mut()).enumerate() {
        if output.blinding_key.is_none() {
            continue;
        }

        let (asset, value) = blinded_output(output, index);

        pst_output.asset_comm = asset.commitment();
        pst_output.amount_comm = value.commitment();
    }
}

/// A case that fails before the program runs (e.g. a malformed witness) panics instead of
/// matching `expect`.
#[track_caller]
pub fn check(program: &Program, witness: impl Into<WitnessValues>, expect: Expect) {
    check_in(program, witness, UnitTx::default(), expect);
}

/// A case that fails before the program runs (e.g. a malformed witness) panics instead of
/// matching `expect`.
#[track_caller]
pub fn check_in(
    program: &Program,
    witness: impl Into<WitnessValues>,
    tx: impl Into<UnitTx>,
    expect: Expect,
) {
    match outcome(run(program, witness, tx)) {
        Ok(actual) => assert_eq!(actual, expect, "unexpected program outcome"),
        Err(error) => panic!("the case failed before the program ran: {error}"),
    }
}

fn outcome(result: Result<(), ProgramError>) -> Result<Expect, ProgramError> {
    let execution = match result {
        Ok(()) => return Ok(Expect::Ok),
        Err(ProgramError::Pruning(execution) | ProgramError::Execution(execution)) => execution,
        Err(other) => return Err(other),
    };

    match execution {
        ExecutionError::JetFailed(_) => Ok(Expect::AssertFailed),
        ExecutionError::ReachedPrunedBranch(_) => Ok(Expect::PrunedBranch),
        other => Err(ProgramError::Execution(other)),
    }
}

fn unit_transaction(
    program: &Program,
    witness: WitnessValues,
    tx: Option<FinalTransaction>,
    network: SimplicityNetwork,
) -> FinalTransaction {
    let script = program.get_script_pubkey(&network);
    let program_input = ProgramInput::new(Box::new(program.clone()), witness);

    let mut ft = tx.unwrap_or_else(default_tx);

    if ft.inputs().is_empty() {
        ft.add_input(default_input(), None);
    }

    // Only the script becomes the program's: the case's asset, amount, sequence and secrets stay,
    // so that the spent input can be confidential or timelocked.
    let spent = &mut ft.inputs_mut()[SPENT_INPUT];
    spent.partial_input.witness_utxo.script_pubkey = script;
    spent.program_input = Some(program_input);

    ft
}

pub fn first_byte_differs(value: u8) -> U256 {
    let mut v = [0; 32];
    v[0] = value;
    v
}

pub fn last_byte_differs(value: u8) -> U256 {
    let mut v = [0; 32];
    v[31] = value;
    v
}
