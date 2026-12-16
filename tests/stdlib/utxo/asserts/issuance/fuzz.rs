use simplex::either::Either;
use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::fuzz::{Expect, FuzzCase, Mutations};
use simplex::{FuzzMode, TestContext};

use simplicityhl_std::artifacts::tests::utxo::asserts::issuance::IssuanceProgram as IssuanceTestProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::issuance::derived_issuance::IssuanceWitness as IssuanceTestWitness;

use crate::common::confidential::Amount1;
use crate::common::fuzz::{FuzzConfig, accepts_with, check, rejects_with, run};
use crate::common::fuzz_arb::arb_amount1_confidential;
use crate::common::issuance_utils::{Issuance, ReferenceTxInput, issuance, issuance_reference_tx};
use crate::common::numerics::U256;
use crate::utxo::asserts::issuance::case::{self, Case, PROGRAM_NAME};

const ANY_CONFIDENTIAL: (u8, [u8; 32]) = (0, [0; 32]);
const ANY_AMOUNT: Amount1 = Either::Right(0);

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

// 0. assert_kind_of_issuance
#[simplex::fuzz]
fn assert_kind_of_issuance_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_kind = issued(witness, case).map(|issued| issued.is_reissuance);
    });

    accepts_with(&context, config, arb_input_index(), |index| {
        case::assert_kind_of_issuance(index, None)
    });
}

#[simplex::fuzz]
fn assert_kind_of_issuance_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<Option<bool>>()),
        |(index, kind)| case::assert_kind_of_issuance(index, kind),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).map(|i| i.is_reissuance) == w.expected_kind)
        },
        true,
    );
}

// 1. assert_issuance
#[simplex::fuzz]
fn assert_issuance_matches_reference(context: TestContext<FuzzMode>) {
    check(
        &context,
        reference_config(),
        arb_input_index(),
        case::assert_issuance,
        |case| accept_if(issued(&witness(case), case).is_some_and(|i| !i.is_reissuance)),
    );
}

// 2. assert_reissuance
#[simplex::fuzz]
fn assert_reissuance_matches_reference(context: TestContext<FuzzMode>) {
    check(
        &context,
        reference_config(),
        arb_input_index(),
        case::assert_reissuance,
        |case| accept_if(issued(&witness(case), case).is_some_and(|i| i.is_reissuance)),
    );
}

// 3. assert_issuance_asset_id
#[simplex::fuzz]
fn assert_issuance_asset_id_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map_or([0; 32], |issued| issued.asset_id);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_issuance_asset_id(index, [0; 32]),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_issuance_asset_id_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<U256>()),
        |(index, amount)| case::assert_issuance_asset_id(index, amount),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.asset_id == w.expected_u256))
        },
        true,
    );
}

// 4. assert_reissuance_token
#[simplex::fuzz]
fn assert_reissuance_token_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map_or([0; 32], |issued| issued.token_id);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_reissuance_token(index, [0; 32]),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_reissuance_token_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<U256>()),
        |(index, amount)| case::assert_reissuance_token(index, amount),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.token_id == w.expected_u256))
        },
        true,
    );
}

// 5. assert_issuance_entropy
#[simplex::fuzz]
fn assert_issuance_entropy_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_u256 = issued(witness, case).map_or([0; 32], |issued| issued.entropy);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_issuance_entropy(index, [0; 32]),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_issuance_entropy_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<U256>()),
        |(index, amount)| case::assert_issuance_entropy(index, amount),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.entropy == w.expected_u256))
        },
        true,
    );
}

// 6. assert_issuance_asset_amount
#[simplex::fuzz]
fn assert_issuance_asset_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_amount = issued(witness, case).map_or(ANY_AMOUNT, Issuance::amount1);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_issuance_asset_amount(index, ANY_AMOUNT),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_issuance_asset_amount_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), arb_amount1_confidential()),
        |(index, amount)| case::assert_issuance_asset_amount(index, amount),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.amount1() == w.expected_amount))
        },
        true,
    );
}

// 7. assert_confidential_issuance_asset_amount
#[simplex::fuzz]
fn assert_confidential_issuance_asset_amount_rejects(context: TestContext<FuzzMode>) {
    // Simplex only builds explicit issuance amounts, so every input fails before comparing.
    rejects_with(&context, reference_config(), arb_input_index(), |index| {
        case::assert_confidential_issuance_asset_amount(index, ANY_CONFIDENTIAL)
    });
}

// 8. assert_explicit_issuance_asset_amount
#[simplex::fuzz]
fn assert_explicit_issuance_asset_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_explicit_amount = issued(witness, case).map_or(0, |issued| issued.amount);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_explicit_issuance_asset_amount(index, 0),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_explicit_issuance_asset_amount_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<u64>()),
        |(index, amount)| case::assert_explicit_issuance_asset_amount(index, amount),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.amount == w.expected_explicit_amount))
        },
        true,
    );
}

// 9. assert_reissuance_token_amount
#[simplex::fuzz]
fn assert_reissuance_token_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_amount = issued(witness, case).map_or(ANY_AMOUNT, Issuance::token_amount1);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_reissuance_token_amount(index, ANY_AMOUNT),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_reissuance_token_amount_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<u64>()),
        |(index, amount)| case::assert_reissuance_token_amount(index, Either::Right(amount)),
        |case| {
            let w = witness(case);
            accept_if(issued(&w, case).is_some_and(|i| i.token_amount1() == w.expected_amount))
        },
        true,
    );
}

// 10. assert_confidential_reissuance_token_amount
#[simplex::fuzz]
fn assert_confidential_reissuance_token_amount_rejects(context: TestContext<FuzzMode>) {
    // Simplex only builds explicit issuance amounts, so every input fails before comparing.
    rejects_with(&context, reference_config(), arb_input_index(), |index| {
        case::assert_confidential_reissuance_token_amount(index, ANY_CONFIDENTIAL)
    });
}

// 11. assert_explicit_reissuance_token_amount
#[simplex::fuzz]
fn assert_explicit_reissuance_token_amount_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_explicit_amount =
            issued(witness, case).map_or(0, |issued| issued.token_amount);
    });

    check(
        &context,
        config,
        arb_input_index(),
        |index| case::assert_explicit_reissuance_token_amount(index, 0),
        |case| accept_if(issued(&witness(case), case).is_some()),
    );
}

#[simplex::fuzz]
fn assert_explicit_reissuance_token_amount_rejects_wrong_value(context: TestContext<FuzzMode>) {
    run(
        &context,
        reference_config(),
        (arb_input_index(), any::<u64>()),
        |(index, amount)| case::assert_explicit_reissuance_token_amount(index, amount),
        |case| {
            let w = witness(case);
            accept_if(
                issued(&w, case).is_some_and(|i| i.token_amount == w.expected_explicit_amount),
            )
        },
        true,
    );
}
