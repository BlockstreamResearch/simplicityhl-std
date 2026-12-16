use simplex::simplicityhl::elements::Sequence;
use simplex::transaction::FinalTransaction;

use crate::common::unit::{SPENT_INPUT, default_tx};

/// The minimum distance the unit and regtest cases enforce, in blocks.
pub const MIN_DISTANCE: u16 = 5;
/// The minimum duration the unit and regtest cases enforce, in 512-second units.
pub const MIN_DURATION: u16 = 5;

/// A relative timelock that BIP68 reads from a sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelativeLock {
    Distance(u16),
    Duration(u16),
}

/// Mirrors `jet::parse_sequence`: `None` for a sequence with the disable flag set.
pub fn relative_lock(sequence: Sequence) -> Option<RelativeLock> {
    // BIP68 reads the lock from the low 16 bits.
    let value = sequence.to_consensus_u32() as u16;

    if sequence.is_height_locked() {
        Some(RelativeLock::Distance(value))
    } else if sequence.is_time_locked() {
        Some(RelativeLock::Duration(value))
    } else {
        None
    }
}

/// [`default_tx`] with `sequence` on the spent input.
pub fn timelock_reference_tx(sequence: Sequence) -> FinalTransaction {
    let mut tx = default_tx();

    tx.inputs_mut()[SPENT_INPUT].partial_input.sequence = Some(sequence);

    tx
}
