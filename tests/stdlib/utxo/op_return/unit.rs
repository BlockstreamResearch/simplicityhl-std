use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::common::case::DispatchCase;
use crate::utxo::op_return::case;
use crate::utxo::op_return::null_datum_utils::{
    ReferenceTxOutput, empty_op_return_output, hash_of_pushed_data, negate_or_reserved,
    null_data_entries, op_return_reference_tx, op_x_minus_1, output_null_datum, pushed_data,
};

const DEFAULT_DATA: &[u8] = &[0, 1];
const OP_PUSHNUM_NEG1: &[u8] = &[0x01, 0x4f];
const OP_RESERVED: &[u8] = &[0x01, 0x50];
const OP_1: &[u8] = &[0x01, 0x51];
const OP_1_TO_16: &[u8] = &[
    0x01, 0x51, 0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x5b, 0x5c, 0x5d, 0x5e, 0x5f,
    0x60,
];

const NONEXISTENT_OUTPUT: u32 = u32::MAX;
const OUT_OF_RANGE_ENTRY: u32 = u32::MAX;

// 0. get_entry_option
#[simplex::unit]
fn get_entry_option(ctx: TestContext<UnitMode>) {
    // 0 = push data (0x12, 0x23), 1 = OP_1, 2 = OP_1NEGATE, 3 = OP_RESERVED.
    const MIXED_ENTRIES: &[u8] = &[1, 0x02, 0x12, 0x23, 0x51, 0x4f, 0x50];
    const PUSHED_DATA: &[u8] = &[0x12, 0x23];

    let entries = [
        pushed_data(0, hash_of_pushed_data(PUSHED_DATA)),
        op_x_minus_1(0),
        negate_or_reserved(0),
        negate_or_reserved(1),
    ];

    for (entry_index, entry) in (0..).zip(entries) {
        case::get_entry_option(0, entry_index, Some(entry))
            .op_return(MIXED_ENTRIES)
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_entry_option_nonexistent_output(ctx: TestContext<UnitMode>) {
    case::get_entry_option(NONEXISTENT_OUTPUT, 0, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_entry_option_not_op_return_output(ctx: TestContext<UnitMode>) {
    case::get_entry_option(0, 0, None).accepts(&ctx);
    case::get_entry_option(1, 0, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_entry_option_out_of_range_entry(ctx: TestContext<UnitMode>) {
    case::get_entry_option(0, 1, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
    case::get_entry_option(0, OUT_OF_RANGE_ENTRY, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_entry_option_rejects_wrong_expectation(ctx: TestContext<UnitMode>) {
    case::get_entry_option(0, 0, None)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
    case::get_entry_option(0, 0, Some(op_x_minus_1(0)))
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn get_entry_option_empty(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::get_entry_option(0, 0, None)
        .outputs(empty())
        .accepts(&ctx);
}

// 1. pushed_data_from_entry
#[simplex::unit]
fn pushed_data_from_entry(ctx: TestContext<UnitMode>) {
    let hash = hash_of_pushed_data(&DEFAULT_DATA[1..]);

    for indicator in 0..4 {
        case::pushed_data_from_entry(pushed_data(indicator, hash), Some((indicator, hash)))
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn pushed_data_from_entry_other_entries_return_none(ctx: TestContext<UnitMode>) {
    case::pushed_data_from_entry(op_x_minus_1(0), None).accepts(&ctx);
    case::pushed_data_from_entry(negate_or_reserved(0), None).accepts(&ctx);
    case::pushed_data_from_entry(negate_or_reserved(1), None).accepts(&ctx);
}

#[simplex::unit]
fn pushed_data_from_entry_rejects_wrong_expectation(ctx: TestContext<UnitMode>) {
    let hash = hash_of_pushed_data(&DEFAULT_DATA[1..]);

    // Wrong indicator, wrong hash, and `None` for pushed data.
    case::pushed_data_from_entry(pushed_data(0, hash), Some((1, hash)))
        .rejects(&ctx, Rejection::Assertion);
    case::pushed_data_from_entry(pushed_data(0, hash), Some((0, [0; 32])))
        .rejects(&ctx, Rejection::Assertion);
    case::pushed_data_from_entry(pushed_data(0, hash), None).rejects(&ctx, Rejection::Assertion);
}

// 2. get_pushed_data
#[simplex::unit]
fn get_pushdata0(ctx: TestContext<UnitMode>) {
    let hash = hash_of_pushed_data(&DEFAULT_DATA[1..]);

    case::get_pushed_data(0, 0, Some((0, hash)))
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushdata1(ctx: TestContext<UnitMode>) {
    // A 76-byte push, which needs OP_PUSHDATA1.
    const DATA: &[u8] = &[0; 77];

    let hash = hash_of_pushed_data(&DATA[1..]);

    case::get_pushed_data(0, 0, Some((1, hash)))
        .op_return(DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushdata2(ctx: TestContext<UnitMode>) {
    // The last 3 bytes are the pushed data.
    const DATA: &[u8] = &[1, 0x4d, 0x03, 0x00, 0xde, 0xad, 0xbe];

    let hash = hash_of_pushed_data(&DATA[4..]);

    case::get_pushed_data(0, 0, Some((2, hash)))
        .op_return(DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushdata4(ctx: TestContext<UnitMode>) {
    // The last 3 bytes are the pushed data.
    const DATA: &[u8] = &[1, 0x4e, 0x03, 0x00, 0x00, 0x00, 0xde, 0xad, 0xbe];

    let hash = hash_of_pushed_data(&DATA[6..]);

    case::get_pushed_data(0, 0, Some((3, hash)))
        .op_return(DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushed_data_nonexistent_output(ctx: TestContext<UnitMode>) {
    case::get_pushed_data(NONEXISTENT_OUTPUT, 0, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushed_data_not_op_return_output(ctx: TestContext<UnitMode>) {
    case::get_pushed_data(0, 0, None).accepts(&ctx);
}

#[simplex::unit]
fn get_pushed_data_out_of_range_entry(ctx: TestContext<UnitMode>) {
    case::get_pushed_data(0, OUT_OF_RANGE_ENTRY, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushed_data_neg1_returns_none(ctx: TestContext<UnitMode>) {
    case::get_pushed_data(0, 0, None)
        .op_return(OP_PUSHNUM_NEG1)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_pushed_data_empty(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::get_pushed_data(0, 0, None)
        .outputs(empty())
        .accepts(&ctx);
}

// 3. op_x_minus_1_from_entry
#[simplex::unit]
fn op_x_minus_1_from_entry(ctx: TestContext<UnitMode>) {
    for value in 0..16 {
        case::op_x_minus_1_from_entry(op_x_minus_1(value), Some(value)).accepts(&ctx);
    }
}

#[simplex::unit]
fn op_x_minus_1_from_entry_returns_none(ctx: TestContext<UnitMode>) {
    case::op_x_minus_1_from_entry(negate_or_reserved(0), None).accepts(&ctx);
    case::op_x_minus_1_from_entry(negate_or_reserved(1), None).accepts(&ctx);
    case::op_x_minus_1_from_entry(pushed_data(0, [0; 32]), None).accepts(&ctx);
}

#[simplex::unit]
fn op_x_minus_1_from_entry_rejects_wrong_expectation(ctx: TestContext<UnitMode>) {
    case::op_x_minus_1_from_entry(op_x_minus_1(0), Some(1)).rejects(&ctx, Rejection::Assertion);
    case::op_x_minus_1_from_entry(op_x_minus_1(0), None).rejects(&ctx, Rejection::Assertion);
}

// 4. get_op_x_minus_1
#[simplex::unit]
fn get_op_x_minus_1(ctx: TestContext<UnitMode>) {
    for value in 0..16_u8 {
        case::get_op_x_minus_1(0, u32::from(value), Some(value))
            .op_return(OP_1_TO_16)
            .accepts(&ctx);
    }
}

#[simplex::unit]
fn get_op_x_minus_1_nonexistent_output(ctx: TestContext<UnitMode>) {
    case::get_op_x_minus_1(NONEXISTENT_OUTPUT, 0, None)
        .op_return(OP_1)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_op_x_minus_1_not_op_return_output(ctx: TestContext<UnitMode>) {
    case::get_op_x_minus_1(0, 0, None).accepts(&ctx);
}

#[simplex::unit]
fn get_op_x_minus_1_out_of_range_entry(ctx: TestContext<UnitMode>) {
    case::get_op_x_minus_1(0, OUT_OF_RANGE_ENTRY, None)
        .op_return(OP_1)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_op_x_minus_1_returns_none(ctx: TestContext<UnitMode>) {
    case::get_op_x_minus_1(0, 0, None)
        .op_return(OP_RESERVED)
        .accepts(&ctx);
    case::get_op_x_minus_1(0, 0, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}
#[simplex::unit]
fn get_op_x_minus_1_empty(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::get_op_x_minus_1(0, 0, None)
        .outputs(empty())
        .accepts(&ctx);
}

// 5. negate_or_reserved_from_entry
#[simplex::unit]
fn negate_or_reserved_from_entry_negate(ctx: TestContext<UnitMode>) {
    case::negate_or_reserved_from_entry(negate_or_reserved(0), Some(0)).accepts(&ctx);
}

#[simplex::unit]
fn negate_or_reserved_from_entry_reserved(ctx: TestContext<UnitMode>) {
    case::negate_or_reserved_from_entry(negate_or_reserved(1), Some(1)).accepts(&ctx);
}

#[simplex::unit]
fn negate_or_reserved_from_entry_returns_none(ctx: TestContext<UnitMode>) {
    case::negate_or_reserved_from_entry(pushed_data(0, hash_of_pushed_data(&[1])), None)
        .accepts(&ctx);
    case::negate_or_reserved_from_entry(op_x_minus_1(0), None).accepts(&ctx);
}

#[simplex::unit]
fn negate_or_reserved_from_entry_rejects_wrong_expectation(ctx: TestContext<UnitMode>) {
    case::negate_or_reserved_from_entry(negate_or_reserved(0), Some(1))
        .rejects(&ctx, Rejection::Assertion);
    case::negate_or_reserved_from_entry(negate_or_reserved(1), None)
        .rejects(&ctx, Rejection::Assertion);
}

// 6. get_negate_or_reserved
#[simplex::unit]
fn get_negate_or_reserved_negate(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(0, 0, Some(0))
        .op_return(OP_PUSHNUM_NEG1)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_reserved(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(0, 0, Some(1))
        .op_return(OP_RESERVED)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_nonexistent_output(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(NONEXISTENT_OUTPUT, 0, None)
        .op_return(OP_RESERVED)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_not_op_return_output(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(0, 0, None).accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_out_of_range_entry(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(0, OUT_OF_RANGE_ENTRY, None)
        .op_return(OP_RESERVED)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_returns_none(ctx: TestContext<UnitMode>) {
    case::get_negate_or_reserved(0, 0, None)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn get_negate_or_reserved_empty(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::get_negate_or_reserved(0, 0, None)
        .outputs(empty())
        .accepts(&ctx);
}

// 7. kind_of_entry
#[simplex::unit]
fn kind_of_entry_pushed_data(ctx: TestContext<UnitMode>) {
    case::kind_of_entry(pushed_data(0, hash_of_pushed_data(&[1])), 0).accepts(&ctx);
}

#[simplex::unit]
fn kind_of_entry_op_x_minus_1(ctx: TestContext<UnitMode>) {
    for value in 0..16 {
        case::kind_of_entry(op_x_minus_1(value), 1).accepts(&ctx);
    }
}

#[simplex::unit]
fn kind_of_entry_negate_or_reserved(ctx: TestContext<UnitMode>) {
    // negate
    case::kind_of_entry(negate_or_reserved(0), 2).accepts(&ctx);
    // reserved
    case::kind_of_entry(negate_or_reserved(1), 2).accepts(&ctx);
}

#[simplex::unit]
fn kind_of_entry_rejects_wrong_kind(ctx: TestContext<UnitMode>) {
    case::kind_of_entry(pushed_data(0, [0; 32]), 1).rejects(&ctx, Rejection::Assertion);
    case::kind_of_entry(op_x_minus_1(0), 2).rejects(&ctx, Rejection::Assertion);
    case::kind_of_entry(negate_or_reserved(0), 0).rejects(&ctx, Rejection::Assertion);
}

// 8. is_output_op_return + assert_output_is_op_return
#[simplex::unit]
fn is_output_op_return_true(ctx: TestContext<UnitMode>) {
    case::is_output_op_return(0, true)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);

    case::assert_output_is_op_return(0)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn is_output_op_return_nonexistent_output_false(ctx: TestContext<UnitMode>) {
    case::is_output_op_return(NONEXISTENT_OUTPUT, false)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);

    case::assert_output_is_op_return(NONEXISTENT_OUTPUT)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn is_output_op_return_false(ctx: TestContext<UnitMode>) {
    case::is_output_op_return(0, false).accepts(&ctx);
    case::assert_output_is_op_return(0).rejects(&ctx, Rejection::Assertion);

    case::is_output_op_return(1, false)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
    case::assert_output_is_op_return(1)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn is_output_op_return_rejects_wrong_expectation(ctx: TestContext<UnitMode>) {
    case::is_output_op_return(0, false)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
    case::is_output_op_return(0, true).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn is_output_op_return_empty(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::is_output_op_return(0, true)
        .outputs(empty())
        .accepts(&ctx);

    case::assert_output_is_op_return(0)
        .outputs(empty())
        .accepts(&ctx);
}

#[simplex::unit]
fn is_output_op_return_malformed_false(ctx: TestContext<UnitMode>) {
    case::is_output_op_return(ReferenceTxOutput::Malformed.get_idx(), false)
        .in_tx(op_return_reference_tx())
        .accepts(&ctx);

    case::assert_output_is_op_return(ReferenceTxOutput::Malformed.get_idx())
        .in_tx(op_return_reference_tx())
        .rejects(&ctx, Rejection::Assertion);
}

// 9. has_entry + assert_has_entry
#[simplex::unit]
fn has_entry_true(ctx: TestContext<UnitMode>) {
    case::has_entry(0, 0, true)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);

    case::assert_has_entry(0, 0)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);
}

#[simplex::unit]
fn has_entry_nonexistent_output_false(ctx: TestContext<UnitMode>) {
    case::has_entry(NONEXISTENT_OUTPUT, 0, false)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);

    case::assert_has_entry(NONEXISTENT_OUTPUT, 0)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn has_entry_out_of_range_entry_false(ctx: TestContext<UnitMode>) {
    case::has_entry(0, OUT_OF_RANGE_ENTRY, false)
        .op_return(DEFAULT_DATA)
        .accepts(&ctx);

    case::assert_has_entry(0, 0).rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn has_entry_output_not_op_return_false(ctx: TestContext<UnitMode>) {
    case::has_entry(0, 0, false).accepts(&ctx);

    case::assert_has_entry(0, OUT_OF_RANGE_ENTRY)
        .op_return(DEFAULT_DATA)
        .rejects(&ctx, Rejection::Assertion);
}

#[simplex::unit]
fn has_entry_empty_op_return_fails(ctx: TestContext<UnitMode>) {
    let empty = || [empty_op_return_output()];

    case::has_entry(0, 0, false).outputs(empty()).accepts(&ctx);

    case::assert_has_entry(0, 0)
        .outputs(empty())
        .rejects(&ctx, Rejection::Assertion);
}

// 11. output_null_datum

#[simplex::unit]
fn reference_tx_matches_model(ctx: TestContext<UnitMode>) {
    let tx = op_return_reference_tx();

    for output_index in 0..=ReferenceTxOutput::COUNT {
        let datum = output_null_datum(&tx, output_index, 0);

        case::is_output_op_return(output_index, datum.is_some())
            .in_tx(tx.clone())
            .accepts(&ctx);

        let entries = tx
            .outputs()
            .get(output_index as usize)
            .and_then(|output| null_data_entries(output.script_pubkey.as_bytes()))
            .map_or(0, |entries| entries.len() as u32);

        for entry_index in 0..=entries {
            let expected = output_null_datum(&tx, output_index, entry_index).flatten();

            case::get_entry_option(output_index, entry_index, expected)
                .in_tx(tx.clone())
                .accepts(&ctx);
        }
    }
}
