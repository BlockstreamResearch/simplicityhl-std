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

pub type UnitTx = Option<FinalTransaction>;

pub fn run(
    program: &Program,
    witness: impl Into<WitnessValues>,
    tx: UnitTx,
) -> Result<(), ProgramError> {
    let network = SimplicityNetwork::default_regtest();
    let witness = witness.into();

    let ft = unit_transaction(program, witness.clone(), tx, network);
    let (mut pst, _) = ft
        .extract_pst()
        .expect("every confidential input of a unit transaction carries its secrets");

    commit_blinded_outputs(&ft, &mut pst);

    program.execute(&pst, &witness, 0, &network).map(|_| ())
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
    check_in(program, witness, None, expect);
}

/// A case that fails before the program runs (e.g. a malformed witness) panics instead of
/// matching `expect`.
#[track_caller]
pub fn check_in(program: &Program, witness: impl Into<WitnessValues>, tx: UnitTx, expect: Expect) {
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
    tx: UnitTx,
    network: SimplicityNetwork,
) -> FinalTransaction {
    let asset = network.policy_asset();
    let utxo = UTXO::explicit(
        OutPoint::new(Txid::from_byte_array([0xf0; 32]), 0),
        program.get_script_pubkey(&network),
        AMOUNT,
        asset,
    );

    let input = PartialInput::new(utxo);
    let program_input = ProgramInput::new(Box::new(program.clone()), witness);

    let Some(mut ft) = tx else {
        let mut ft = FinalTransaction::new();

        ft.add_program_input(input, program_input, None);
        ft.add_output(PartialOutput::new(
            Script::from(vec![OP_PUSHNUM_1.into_u8()]),
            AMOUNT,
            asset,
        ));

        return ft;
    };

    match ft.inputs_mut().first_mut() {
        Some(first) => {
            // Only the script becomes the program's: the case's asset, amount and secrets stay, so
            // that the spent input can be confidential.
            first.partial_input.witness_utxo.script_pubkey = input.witness_utxo.script_pubkey;
            first.program_input = Some(program_input);
        }
        None => ft.add_program_input(input, program_input, None),
    }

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
