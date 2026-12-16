use simplex::simplicityhl::elements::Sequence;

use simplicityhl_std::artifacts::tests::timelocks::TimelocksProgram;

use crate::common::case::DispatchCase;
use crate::common::core::{Expect, run_with_sequence};
use crate::timelocks::case::{self, Case};
use crate::timelocks::timelock_utils::{MIN_DISTANCE, MIN_DURATION};

/// Funds the program and spends it right away with `sequence`, so no declared relative
/// timelock has passed on-chain.
fn spend_at_once(
    context: &simplex::TestContext,
    case: Case,
    sequence: Sequence,
    expect: Expect,
) -> anyhow::Result<()> {
    let program = TimelocksProgram::new(Case::arguments());

    run_with_sequence(context, program, case.into_witness(), sequence, 0, expect)
}

// 0. enforce_relative_distance

#[simplex::test]
fn enforce_relative_distance_sufficient_declared_insufficient_real_is_rejected(
    context: simplex::TestContext,
) -> anyhow::Result<()> {
    // Local execution succeeds; the node's BIP68 check rejects the broadcast.
    spend_at_once(
        &context,
        case::enforce_relative_distance(MIN_DISTANCE),
        Sequence::from_height(MIN_DISTANCE),
        Expect::BroadcastRejected,
    )
}

// 1. enforce_relative_duration

#[simplex::test]
fn enforce_relative_duration_sufficient_declared_insufficient_real_is_rejected(
    context: simplex::TestContext,
) -> anyhow::Result<()> {
    // Local execution succeeds; the node's BIP68 check rejects the broadcast.
    spend_at_once(
        &context,
        case::enforce_relative_duration(MIN_DURATION),
        Sequence::from_512_second_intervals(MIN_DURATION),
        Expect::BroadcastRejected,
    )
}

// Currently, the duration happy path can't be tested on a node: it needs median-time-past to
// advance, and Simplex can't mine blocks with later timestamps. The unit tests cover it.
