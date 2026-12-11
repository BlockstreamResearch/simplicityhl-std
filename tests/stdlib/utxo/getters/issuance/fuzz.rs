use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::fuzz::{Expect, FuzzCase, Mutations};
use simplex::{FuzzMode, TestContext};

use simplicityhl_std::artifacts::tests::utxo::getters::issuance::IssuanceProgram as IssuanceTestProgram;
use simplicityhl_std::artifacts::tests::utxo::getters::issuance::derived_issuance::IssuanceWitness as IssuanceTestWitness;

use crate::common::confidential::Confidential1;
use crate::common::fuzz::{FuzzConfig, accepts_with, check, rejects_with};
use crate::utxo::getters::issuance::case::{self, Case, PROGRAM_NAME};
use crate::utxo::getters::issuance::issuance_utils::{
    Issuance, ReferenceTxInput, issuance, issuance_reference_tx,
};

/// Default confidential value `(parity, x)`.
/// The confidential getters' expectation; no case reaches the comparison.
const ANY_CONFIDENTIAL: Confidential1 = (0, [0; 32]);

fn reference_config() -> FuzzConfig<Case> {
    FuzzConfig::new(issuance_reference_tx()).mutations(Mutations::none().layout().everywhere())
}

/// What the input at the witness index issues in the mutated transaction.
fn issued(witness: &IssuanceTestWitness, case: &FuzzCase<'_>) -> Option<Issuance> {
    issuance(case.transaction(), witness.input_index)
}

fn witness(case: &FuzzCase<'_>) -> IssuanceTestWitness {
    case.program::<IssuanceTestProgram>(PROGRAM_NAME)
        .witness()
        .clone()
}

fn accept_if(accept: bool) -> Expect {
    if accept {
        Expect::Accept
    } else {
        Expect::Reject
    }
}

fn arb_input_index() -> impl Strategy<Value = u32> {
    prop_oneof![0..=ReferenceTxInput::COUNT, any::<u32>()]
}

// 0. kind_of_issuance

#[simplex::fuzz]
fn kind_of_issuance_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_kind = issued(witness, case).map(|issued| issued.is_reissuance);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::kind_of_issuance(index, None)
    });
}

// 1. is_issuance

#[simplex::fuzz]
fn is_issuance_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_bool = issued(witness, case).is_some_and(|issued| !issued.is_reissuance);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::is_issuance(index, false)
    });
}

// 2. is_reissuance

#[simplex::fuzz]
fn is_reissuance_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_bool = issued(witness, case).is_some_and(|issued| issued.is_reissuance);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::is_reissuance(index, false)
    });
}

// 3. get_issuance_asset_id

#[simplex::fuzz]
fn get_issuance_asset_id_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map(|issued| issued.asset_id);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::get_issuance_asset_id(index, None)
    });
}

// 4. get_reissuance_token

#[simplex::fuzz]
fn get_reissuance_token_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map(|issued| issued.token_id);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::get_reissuance_token(index, None)
    });
}

// 5. get_issuance_entropy

#[simplex::fuzz]
fn get_issuance_entropy_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map(|issued| issued.entropy);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::get_issuance_entropy(index, None)
    });
}

// 6. get_issuance_asset_amount

#[simplex::fuzz]
fn get_issuance_asset_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_amount = issued(witness, case).map(Issuance::amount1);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::get_issuance_asset_amount(index, None)
    });
}

// 7. get_confidential_issuance_asset_amount

#[simplex::fuzz]
fn get_confidential_issuance_asset_amount_rejects(context: TestContext<FuzzMode>) {
    // Simplex only builds explicit issuance amounts, so every input fails before comparing.
    rejects_with(&context, reference_config(), arb_input_index(), |index| {
        case::get_confidential_issuance_asset_amount(index, ANY_CONFIDENTIAL)
    });
}

// 8. get_explicit_issuance_asset_amount

#[simplex::fuzz]
fn get_explicit_issuance_asset_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_explicit_amount = issued(witness, case).map_or(0, |issued| issued.amount);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::get_explicit_issuance_asset_amount(index, 0),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

// 9. get_reissuance_token_amount

#[simplex::fuzz]
fn get_reissuance_token_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_amount = issued(witness, case).map(Issuance::token_amount1);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::get_reissuance_token_amount(index, None)
    });
}

// 10. get_confidential_reissuance_token_amount

/// Simplex only builds explicit issuance amounts, so every input fails before comparing.
#[simplex::fuzz]
fn get_confidential_reissuance_token_amount_rejects(context: TestContext<FuzzMode>) {
    rejects_with(&context, reference_config(), arb_input_index(), |index| {
        case::get_confidential_reissuance_token_amount(index, ANY_CONFIDENTIAL)
    });
}

// 11. get_explicit_reissuance_token_amount

#[simplex::fuzz]
fn get_explicit_reissuance_token_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_explicit_amount =
            issued(witness, case).map_or(0, |issued| issued.token_amount);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::get_explicit_reissuance_token_amount(index, 0),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}
