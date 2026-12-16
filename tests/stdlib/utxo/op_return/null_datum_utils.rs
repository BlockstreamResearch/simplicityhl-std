use simplex::either::Either;
use simplex::simplicityhl::elements::opcodes::{self, All};
use simplex::simplicityhl::elements::script::Builder;
use simplex::simplicityhl::elements::{AssetId, Script};
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, UTXO};

/// One entry of a null data (`OP_RETURN`) output, as [`jet::output_null_datum`] returns it:
/// - `Left((x, sha256(data)))`: pushed data, `x` is 0 for an immediate push and 1, 2, 3 for
///   `OP_PUSHDATA1/2/4`;
/// - `Right(Left(0 | 1))`: `OP_1NEGATE` or `OP_RESERVED`;
/// - `Right(Right(x - 1))`: `OP_x` for `x` in `1..=16`.
pub type OpReturnEntry = Either<PushedData, Either<u8, u8>>;

/// `(x, sha256(data))` of a pushed data entry, see [`OpReturnEntry`].
pub type PushedData = (u8, [u8; 32]);

const OP_RETURN: u8 = 0x6a;
const OP_PUSHDATA1: u8 = 0x4c;
const OP_PUSHDATA2: u8 = 0x4d;
const OP_PUSHDATA4: u8 = 0x4e;
const OP_1NEGATE: u8 = 0x4f;
const OP_RESERVED: u8 = 0x50;
const OP_1: u8 = 0x51;
const OP_16: u8 = 0x60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceTxOutput {
    PushData0,
    NotOpReturn,
    Mixed,
    Empty,
    PushData1,
    Op1To16,
    Malformed,
    Fee,
}

impl ReferenceTxOutput {
    /// The number of outputs, including the first index that does not exist.
    pub const COUNT: u32 = Self::Fee as u32 + 1;

    /// The index of this output in [`op_return_reference_tx`].
    pub fn get_idx(self) -> u32 {
        self as u32
    }
}

/// `Left((indicator, hash))`: pushed data.
pub fn pushed_data(indicator: u8, hash: [u8; 32]) -> OpReturnEntry {
    Either::Left((indicator, hash))
}

/// `Right(Left(indicator))`: `OP_1NEGATE` (0) or `OP_RESERVED` (1).
pub fn negate_or_reserved(indicator: u8) -> OpReturnEntry {
    Either::Right(Either::Left(indicator))
}

/// `Right(Right(value))`: `OP_x` with `value = x - 1`.
pub fn op_x_minus_1(value: u8) -> OpReturnEntry {
    Either::Right(Either::Right(value))
}

/// SHA256 of `data`, the `hash` of a `Left` pushed data entry.
pub fn hash_of_pushed_data(data: &[u8]) -> [u8; 32] {
    Script::from(data.to_vec()).wscript_hash().to_byte_array()
}

/// Create an `OP_RETURN` script from bytes, where the first byte indicates whether
/// the rest is an immediate push (`0x00`) or raw opcodes.
pub fn create_op_return_script(data: &[u8]) -> Script {
    let mut builder = Builder::new().push_opcode(opcodes::all::OP_RETURN);

    if data[0] == 0x00 {
        builder = builder.push_slice(&data[1..]);
    } else {
        for i in &data[1..] {
            builder = builder.push_opcode(All::from(*i));
        }
    }

    builder.into_script()
}

pub fn op_return_output(data: &[u8]) -> PartialOutput {
    script_output(create_op_return_script(data))
}

/// An output that is not `OP_RETURN`.
pub fn plain_output() -> PartialOutput {
    script_output(Script::from(vec![OP_1]))
}

/// A bare `OP_RETURN`: null data without entries.
pub fn empty_op_return_output() -> PartialOutput {
    script_output(Script::from(vec![OP_RETURN]))
}

/// A transaction with a placeholder input 0 for the program and `outputs`.
pub fn tx_with_outputs(outputs: impl IntoIterator<Item = PartialOutput>) -> FinalTransaction {
    let mut tx = FinalTransaction::new();
    tx.add_input(PartialInput::new(UTXO::default()), None);

    for output in outputs {
        tx.add_output(output);
    }

    tx
}

/// One transaction with every kind of output the `OP_RETURN` functions distinguish,
/// laid out as [`ReferenceTxOutput`] describes.
pub fn op_return_reference_tx() -> FinalTransaction {
    let mut op_1_to_16 = vec![1];
    op_1_to_16.extend(OP_1..=OP_16);

    tx_with_outputs([
        op_return_output(&[0, 1]),
        plain_output(),
        op_return_output(&[1, 0x02, 0x12, 0x23, OP_1, OP_1NEGATE, OP_RESERVED]),
        empty_op_return_output(),
        op_return_output(&[0; 77]),
        op_return_output(&op_1_to_16),
        script_output(Script::from(vec![OP_RETURN, 0xac])),
        script_output(Script::new()),
    ])
}

/// Mirrors what `jet::output_null_datum` returns in `tx`:
/// * `None` when the output does not exist or is not null data;
/// * `Some(None)` when the output is null data but has no entry at `entry_index`;
/// * `Some(Some(entry))` otherwise.
pub fn output_null_datum(
    tx: &FinalTransaction,
    output_index: u32,
    entry_index: u32,
) -> Option<Option<OpReturnEntry>> {
    let output = tx.outputs().get(usize::try_from(output_index).ok()?)?;
    let entries = null_data_entries(output.script_pubkey.as_bytes())?;

    Some(
        usize::try_from(entry_index)
            .ok()
            .and_then(|index| entries.get(index).copied()),
    )
}

/// The entries of a null-data script, `None` when `script` is not null data.
/// Mirrors `parseNullData` of the Simplicity C [implementation][1].
///
/// [1]: https://github.com/BlockstreamResearch/rust-simplicity/blob/master/simplicity-sys/depend/simplicity/elements/env.c#L189-L234
pub fn null_data_entries(script: &[u8]) -> Option<Vec<OpReturnEntry>> {
    let (&first, mut rest) = script.split_first()?;

    if first != OP_RETURN {
        return None;
    }

    let mut entries = Vec::new();

    while let Some((&code, tail)) = rest.split_first() {
        rest = tail;

        let entry = match code {
            OP_1..=OP_16 => op_x_minus_1(code - OP_1),
            OP_1NEGATE | OP_RESERVED => negate_or_reserved(code - OP_1NEGATE),
            ..OP_1NEGATE => {
                let (indicator, length_bytes) = match code {
                    OP_PUSHDATA1 => (1, 1),
                    OP_PUSHDATA2 => (2, 2),
                    OP_PUSHDATA4 => (3, 4),
                    _ => (0, 0),
                };

                let length = if indicator == 0 {
                    usize::from(code)
                } else {
                    let (length, tail) = rest.split_at_checked(length_bytes)?;
                    rest = tail;

                    length
                        .iter()
                        .rev()
                        .fold(0, |length, byte| length << 8 | usize::from(*byte))
                };

                let (data, tail) = rest.split_at_checked(length)?;
                rest = tail;

                pushed_data(indicator, hash_of_pushed_data(data))
            }
            _ => return None,
        };

        entries.push(entry);
    }

    Some(entries)
}

fn script_output(script: Script) -> PartialOutput {
    PartialOutput::new(script, 0, AssetId::default())
}

#[test]
fn reference_tx_null_data_model() {
    let tx = op_return_reference_tx();

    let entries_len = |output| {
        output_null_datum(&tx, output, 0).map(|_| {
            let script = &tx.outputs()[output as usize].script_pubkey;

            null_data_entries(script.as_bytes())
                .expect("null data")
                .len()
        })
    };

    assert_eq!(entries_len(ReferenceTxOutput::PushData0.get_idx()), Some(1));
    assert_eq!(entries_len(ReferenceTxOutput::NotOpReturn.get_idx()), None);
    assert_eq!(entries_len(ReferenceTxOutput::Mixed.get_idx()), Some(4));
    assert_eq!(entries_len(ReferenceTxOutput::Empty.get_idx()), Some(0));
    assert_eq!(entries_len(ReferenceTxOutput::PushData1.get_idx()), Some(1));
    assert_eq!(entries_len(ReferenceTxOutput::Op1To16.get_idx()), Some(16));
    assert_eq!(entries_len(ReferenceTxOutput::Malformed.get_idx()), None);
    assert_eq!(entries_len(ReferenceTxOutput::Fee.get_idx()), None);
    assert_eq!(entries_len(ReferenceTxOutput::COUNT), None);
}
