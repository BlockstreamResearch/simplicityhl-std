use simplex::elements::{FuzzCase, FuzzMode, TestContext};
use simplex::fuzz::Mutations;
use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::simplicityhl::elements::Sequence;

use crate::common::fuzz::{FuzzConfig, accept_if, check, witness};
use crate::common::unit::SPENT_INPUT;
use crate::timelocks::case::{self, Case};
use crate::timelocks::timelock_utils::{RelativeLock, relative_lock, timelock_reference_tx};

/// The relative timelock of the template transaction, before the sequence mutations.
const BASE_LOCK: u16 = 5;

/// [`timelock_reference_tx`] with `sequence`, which the timelock mutations replace with final,
/// zero and block-based sequences.
fn timelock_config(sequence: Sequence) -> FuzzConfig<Case> {
    FuzzConfig::new(timelock_reference_tx(sequence)).mutations(Mutations::none().timelocks())
}

/// The relative timelock of the spent input in the mutated transaction.
fn spent_lock(case: &FuzzCase<'_>) -> Option<RelativeLock> {
    relative_lock(case.input_sequence(SPENT_INPUT))
}

/// Minimums around [`BASE_LOCK`], or any `u16`.
fn arb_minimum() -> impl Strategy<Value = u16> {
    prop_oneof![0..=2 * BASE_LOCK, any::<u16>()]
}

// 0. enforce_relative_distance

#[simplex::fuzz]
fn enforce_relative_distance_matches_bip68(context: TestContext<FuzzMode>) {
    check(
        &context,
        timelock_config(Sequence::from_height(BASE_LOCK)),
        arb_minimum(),
        case::enforce_relative_distance,
        |case| {
            let min_distance = witness::<Case>(case).min_distance;

            accept_if(matches!(
                spent_lock(case),
                Some(RelativeLock::Distance(distance)) if min_distance <= distance
            ))
        },
    );
}

// 1. enforce_relative_duration

#[simplex::fuzz]
fn enforce_relative_duration_matches_bip68(context: TestContext<FuzzMode>) {
    check(
        &context,
        timelock_config(Sequence::from_512_second_intervals(BASE_LOCK)),
        arb_minimum(),
        case::enforce_relative_duration,
        |case| {
            let min_duration = witness::<Case>(case).min_duration;

            accept_if(matches!(
                spent_lock(case),
                Some(RelativeLock::Duration(duration)) if min_duration <= duration
            ))
        },
    );
}
