use simplex::Rejection;
use simplex::elements::{ElementsNetwork, FinalTransaction, TestContext, UnitMode};

use crate::common::case::DispatchCase;
use crate::utxo::getters::script_hash::case::{self, Case};
use crate::utxo::tx_utils::IndexType::{Input, Output};
use crate::utxo::tx_utils::{
    EXPLICIT, INPUT_COUNT, MISSING, OUTPUT_COUNT, PROGRAM, Repr, reference_tx, script_hash,
};

const WRONG_HASH: [u8; 32] = [0xab; 32];

fn tx() -> FinalTransaction {
    reference_tx(Repr::Explicit)
}

/// The hash of the program's script, which the unit runner puts on input [`PROGRAM`].
fn program_script_hash() -> [u8; 32] {
    Case::program()
        .get_script_pubkey(&ElementsNetwork::default_regtest())
        .wscript_hash()
        .to_byte_array()
}

// 0. get_script_hash

#[simplex::unit]
fn get_script_hash_input(ctx: TestContext<UnitMode>) {
    let tx = tx();

    case::get_script_hash(Input, PROGRAM, program_script_hash())
        .in_tx(tx.clone())
        .accepts(&ctx);

    for index in EXPLICIT..INPUT_COUNT {
        case::get_script_hash(Input, index, script_hash(&tx, Input, index))
            .in_tx(tx.clone())
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_script_hash_output(ctx: TestContext<UnitMode>) {
    let tx = tx();

    for index in 0..OUTPUT_COUNT {
        case::get_script_hash(Output, index, script_hash(&tx, Output, index))
            .in_tx(tx.clone())
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_script_hash_rejects_wrong_hash(ctx: TestContext<UnitMode>) {
    case::get_script_hash(Input, EXPLICIT, WRONG_HASH)
        .in_tx(tx())
        .rejects(&ctx, Rejection::Assertion);
    case::get_script_hash(Output, EXPLICIT, WRONG_HASH)
        .in_tx(tx())
        .rejects(&ctx, Rejection::Assertion);
}

/// The input and the output at one index have different scripts.
#[simplex::unit]
fn get_script_hash_rejects_other_side(ctx: TestContext<UnitMode>) {
    let tx = tx();

    case::get_script_hash(Output, EXPLICIT, script_hash(&tx, Input, EXPLICIT))
        .in_tx(tx.clone())
        .rejects(&ctx, Rejection::Assertion);
    case::get_script_hash(Input, EXPLICIT, script_hash(&tx, Output, EXPLICIT))
        .in_tx(tx)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn get_script_hash_missing_index(ctx: TestContext<UnitMode>) {
    let tx = tx();
    let input_hash = script_hash(&tx, Input, EXPLICIT);
    let output_hash = script_hash(&tx, Output, EXPLICIT);

    for index in [INPUT_COUNT, MISSING] {
        case::get_script_hash(Input, index, input_hash)
            .in_tx(tx.clone())
            .rejects(&ctx, Rejection::Unwrap);
    }

    for index in [OUTPUT_COUNT, MISSING] {
        case::get_script_hash(Output, index, output_hash)
            .in_tx(tx.clone())
            .rejects(&ctx, Rejection::Unwrap);
    }
}

// 1. get_input_script_hash

#[simplex::unit]
fn get_input_script_hash(ctx: TestContext<UnitMode>) {
    let tx = tx();

    case::get_input_script_hash(PROGRAM, program_script_hash())
        .in_tx(tx.clone())
        .accepts(&ctx);

    for index in EXPLICIT..INPUT_COUNT {
        case::get_input_script_hash(index, script_hash(&tx, Input, index))
            .in_tx(tx.clone())
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_input_script_hash_rejects_wrong_hash(ctx: TestContext<UnitMode>) {
    let tx = tx();

    case::get_input_script_hash(EXPLICIT, WRONG_HASH)
        .in_tx(tx.clone())
        .rejects(&ctx, Rejection::Assertion);
    case::get_input_script_hash(EXPLICIT, script_hash(&tx, Output, EXPLICIT))
        .in_tx(tx)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn get_input_script_hash_missing_index(ctx: TestContext<UnitMode>) {
    let tx = tx();
    let hash = script_hash(&tx, Input, EXPLICIT);

    for index in [INPUT_COUNT, MISSING] {
        case::get_input_script_hash(index, hash)
            .in_tx(tx.clone())
            .rejects(&ctx, Rejection::Unwrap);
    }
}

// 2. get_output_script_hash

#[simplex::unit]
fn get_output_script_hash(ctx: TestContext<UnitMode>) {
    let tx = tx();

    for index in 0..OUTPUT_COUNT {
        case::get_output_script_hash(index, script_hash(&tx, Output, index))
            .in_tx(tx.clone())
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_output_script_hash_rejects_wrong_hash(ctx: TestContext<UnitMode>) {
    let tx = tx();

    case::get_output_script_hash(EXPLICIT, WRONG_HASH)
        .in_tx(tx.clone())
        .rejects(&ctx, Rejection::Assertion);
    case::get_output_script_hash(EXPLICIT, script_hash(&tx, Input, EXPLICIT))
        .in_tx(tx)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn get_output_script_hash_missing_index(ctx: TestContext<UnitMode>) {
    let tx = tx();
    let hash = script_hash(&tx, Output, EXPLICIT);

    for index in [OUTPUT_COUNT, MISSING] {
        case::get_output_script_hash(index, hash)
            .in_tx(tx.clone())
            .rejects(&ctx, Rejection::Unwrap);
    }
}
