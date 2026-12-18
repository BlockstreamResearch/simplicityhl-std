use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};
use simplex::simplicityhl::elements::Sequence;

use crate::common::case::DispatchCase;
use crate::timelocks::case;
use crate::timelocks::timelock_utils::{MIN_DISTANCE, MIN_DURATION, timelock_reference_tx};

/// The last version that does not enforce BIP68 relative timelocks.
const VERSION_WITHOUT_BIP68: u32 = 1;

// 0. enforce_relative_distance

#[simplex::unit]
fn enforce_relative_distance_tx_version_below_2_fails(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_height(MIN_DISTANCE));

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .in_version(VERSION_WITHOUT_BIP68)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn enforce_relative_distance_disabled_sequence_is_pruned(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::MAX);

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Unwrap);
}

#[simplex::unit]
fn enforce_relative_distance_duration_sequence_is_pruned(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_512_second_intervals(MIN_DISTANCE));

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Unwrap);
}

#[simplex::unit]
fn enforce_relative_distance_below_minimum_fails(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_height(MIN_DISTANCE - 1));

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn enforce_relative_distance_equal_minimum_succeeds(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_height(MIN_DISTANCE));

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .accepts(&ctx);
}

#[simplex::unit]
fn enforce_relative_distance_above_minimum_succeeds(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_height(MIN_DISTANCE + 1));

    case::enforce_relative_distance(MIN_DISTANCE)
        .in_tx(tx)
        .accepts(&ctx);
}

// 1. enforce_relative_duration

#[simplex::unit]
fn enforce_relative_duration_tx_version_below_2_fails(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_512_second_intervals(MIN_DURATION));

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .in_version(VERSION_WITHOUT_BIP68)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn enforce_relative_duration_disabled_sequence_is_pruned(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::MAX);

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Unwrap);
}

#[simplex::unit]
fn enforce_relative_duration_distance_sequence_is_pruned(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_height(MIN_DURATION));

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Unwrap);
}

#[simplex::unit]
fn enforce_relative_duration_below_minimum_fails(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_512_second_intervals(MIN_DURATION - 1));

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn enforce_relative_duration_equal_minimum_succeeds(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_512_second_intervals(MIN_DURATION));

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .accepts(&ctx);
}

#[simplex::unit]
fn enforce_relative_duration_above_minimum_succeeds(ctx: TestContext<UnitMode>) {
    let tx = timelock_reference_tx(Sequence::from_512_second_intervals(MIN_DURATION + 1));

    case::enforce_relative_duration(MIN_DURATION)
        .in_tx(tx)
        .accepts(&ctx);
}
