use simplex::fuzz::proptest::prelude::any;
use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::fuzz::{FuzzCase, Mutations};
use simplex::{FuzzMode, TestContext};

use simplicityhl_std::artifacts::tests::utxo::op_return::derived_op_return::OpReturnWitness as OpReturnTestWitness;

use crate::common::fuzz::{FuzzConfig, accept_if, accepts_with, check, witness};
use crate::common::fuzz_arb::arb_index;
use crate::utxo::op_return::case::{self, Case};
use crate::utxo::op_return::null_datum_utils::{
    OpReturnEntry, ReferenceTxOutput, op_return_reference_tx, output_null_datum,
};

/// The most entries an output of the reference transaction has (`OP_1 .. OP_16`).
const MAX_ENTRIES: u32 = 16;

fn reference_config() -> FuzzConfig<Case> {
    FuzzConfig::new(op_return_reference_tx()).mutations(Mutations::none().layout().everywhere())
}

fn null_datum(witness: &OpReturnTestWitness, case: &FuzzCase<'_>) -> Option<Option<OpReturnEntry>> {
    output_null_datum(
        case.transaction(),
        witness.output_index,
        witness.entry_index,
    )
}

fn arb_output_index() -> impl Strategy<Value = u32> {
    arb_index(ReferenceTxOutput::COUNT)
}

fn arb_entry_index() -> impl Strategy<Value = u32> {
    arb_index(MAX_ENTRIES)
}

fn arb_position() -> impl Strategy<Value = (u32, u32)> {
    (arb_output_index(), arb_entry_index())
}

fn arb_position_higher_acception_rate() -> impl Strategy<Value = (u32, u32)> {
    prop_oneof![
       3 => (0..=ReferenceTxOutput::COUNT, 0..=MAX_ENTRIES),
        1 => (any::<u32>(), any::<u32>()),
    ]
}

// 0. get_entry_option
#[simplex::fuzz]
fn get_entry_option_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_entry = null_datum(witness, case).flatten();
    });

    accepts_with(&context, config, arb_position(), |(output, entry)| {
        case::get_entry_option(output, entry, None)
    });
}

// 8. is_output_op_return + assert_output_is_op_return
#[simplex::fuzz]
fn is_output_op_return_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_bool = null_datum(witness, case).is_some();
    });

    accepts_with(&context, config, arb_output_index(), |output| {
        case::is_output_op_return(output, false)
    });
}

#[simplex::fuzz]
fn assert_output_is_op_return_matches_reference(context: TestContext<FuzzMode>) {
    check(
        &context,
        reference_config(),
        arb_output_index(),
        case::assert_output_is_op_return,
        |case| accept_if(null_datum(&witness::<Case>(case), case).is_some()),
    );
}

// 9. has_entry + assert_has_entry
#[simplex::fuzz]
fn has_entry_matches_reference(context: TestContext<FuzzMode>) {
    let config = reference_config().requires_witness(|witness, case| {
        witness.expected_bool = null_datum(witness, case).flatten().is_some();
    });

    accepts_with(&context, config, arb_position(), |(output, entry)| {
        case::has_entry(output, entry, false)
    });
}

#[simplex::fuzz]
fn assert_has_entry_matches_reference(context: TestContext<FuzzMode>) {
    check(
        &context,
        reference_config(),
        arb_position_higher_acception_rate(),
        |(output, entry)| case::assert_has_entry(output, entry),
        |case| accept_if(null_datum(&witness::<Case>(case), case).flatten().is_some()),
    );
}
