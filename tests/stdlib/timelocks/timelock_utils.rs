use simplex::program::Program;
use simplex::provider::SimplicityNetwork;
use simplex::simplicityhl::elements::opcodes::all::OP_PUSHNUM_1;
use simplex::simplicityhl::elements::pset::PartiallySignedTransaction;
use simplex::simplicityhl::elements::{OutPoint, Script, Sequence, Txid};
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, UTXO};

const AMOUNT: u64 = 1_000;

/// The input the program spends.
pub const SPENT_INPUT: usize = 0;

/// BIP68 bit 31: the sequence declares no relative timelock.
const DISABLE_FLAG: u32 = 1 << 31;

/// BIP68 bit 22: the relative timelock counts 512-second units instead of blocks.
const TYPE_FLAG: u32 = 1 << 22;

/// A relative timelock that BIP68 reads from a sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeLock {
    Distance(u16),
    Duration(u16),
}

/// Mirrors `jet::parse_sequence`: `None` for a sequence with the disable flag set.
pub fn relative_lock(sequence: Sequence) -> Option<RelativeLock> {
    let sequence = sequence.to_consensus_u32();
    let value = (sequence & 0xffff) as u16;

    if sequence & DISABLE_FLAG != 0 {
        None
    } else if sequence & TYPE_FLAG != 0 {
        Some(RelativeLock::Duration(value))
    } else {
        Some(RelativeLock::Distance(value))
    }
}

pub fn seq_disabled() -> Sequence {
    Sequence::MAX
}

pub fn seq_distance(blocks: u16) -> Sequence {
    Sequence::from_consensus(u32::from(blocks))
}

/// `units` counts 512-second intervals.
pub fn seq_duration(units: u16) -> Sequence {
    Sequence::from_consensus(TYPE_FLAG | u32::from(units))
}

/// One explicit input with `sequence` and one output that takes its whole amount.
pub fn timelock_reference_tx(sequence: Sequence) -> FinalTransaction {
    let asset = SimplicityNetwork::default_regtest().policy_asset();
    let txid = Txid::from_byte_array([0xf0; 32]);

    let utxo = UTXO::explicit(OutPoint::new(txid, 0), Script::new(), AMOUNT, asset);

    let mut tx = FinalTransaction::new();

    tx.add_input(PartialInput::new(utxo).with_sequence(sequence), None);
    tx.add_output(PartialOutput::new(
        Script::from(vec![OP_PUSHNUM_1.into_u8()]),
        AMOUNT,
        asset,
    ));

    tx
}

/// `tx` with [`SPENT_INPUT`] locked by `program`, as a PSET of `version`.
/// [`FinalTransaction`] always builds version 2, so the version is set on the PSET.
pub fn versioned_pst(
    program: &Program,
    mut tx: FinalTransaction,
    version: u32,
) -> PartiallySignedTransaction {
    let network = SimplicityNetwork::default_regtest();

    tx.inputs_mut()[SPENT_INPUT]
        .partial_input
        .witness_utxo
        .script_pubkey = program.get_script_pubkey(&network);

    let (mut pst, _) = tx
        .extract_pst()
        .expect("every input of the transaction is explicit");

    pst.global.tx_data.version = version;

    pst
}
