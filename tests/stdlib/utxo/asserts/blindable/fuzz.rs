use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::sample::select;
use simplex::fuzz::proptest::strategy::Strategy;
use simplex::fuzz::{FuzzCase, Mutations};
use simplex::simplicityhl::elements::TxOut;
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{FuzzConfig, accepts_with, rejects_with};
use crate::utxo::asserts::blindable::case::{Blindable, Case, Expected, FunctionToTest, Witness};
use crate::utxo::asserts::tx_utils::{
    FUZZ_MAX_INDEX, IndexType, PROGRAM, Repr, blinded_input, fuzz_tx, txout, unblinded,
};

/// `function` passes on the value of the entry it names, wherever the mutations moved it, and the
/// engine checks that it fails on the generated value in place of each bound field.
pub fn matches<B: Blindable>(context: &TestContext<FuzzMode>, function: FunctionToTest) {
    let config = config::<B>(function.is_explicit()).requires_witness(move |witness, case| {
        let (index_type, index, _) = bind_position::<B>(function, witness, case);

        read::<B>(function, case, index_type, index).set(witness);
    });

    accepts_with(context, config, arb_call(function), move |call| {
        build::<B>(function, call)
    });
}

/// `function` fails on the value of the entry it names with one component off.
pub fn rejects_wrong_value<B: Blindable>(
    context: &TestContext<FuzzMode>,
    function: FunctionToTest,
) {
    let config = config::<B>(function.is_explicit()).binds_witness(move |witness, case| {
        let (index_type, index, drawn) = bind_position::<B>(function, witness, case);
        let wrong = read::<B>(function, case, index_type, index).wrong();

        // The binding draws nothing itself, so the drawn index also picks the wrong component.
        wrong[drawn as usize % wrong.len()].set(witness);
    });

    rejects_with(context, config, arb_call(function), move |call| {
        build::<B>(function, call)
    });
}

pub fn explicit_functions_reject_confidential<B: Blindable>(context: &TestContext<FuzzMode>) {
    rejects_other_family::<B>(context, true);
}

pub fn confidential_functions_reject_explicit<B: Blindable>(context: &TestContext<FuzzMode>) {
    rejects_other_family::<B>(context, false);
}

/// Any function of one family on any entry of a transaction made of the other, expecting the
/// entry's asset and amount in the function's form, so that only the representation can fail it.
/// The confidential form is the commitments the entry has as a blinded input.
fn rejects_other_family<B: Blindable>(context: &TestContext<FuzzMode>, explicit: bool) {
    let functions: Vec<FunctionToTest> = FunctionToTest::ALL
        .into_iter()
        .filter(|function| function.is_explicit() == explicit)
        .collect();

    let calls = select(functions).prop_flat_map(|function| {
        (
            Just(function),
            arb_position(function.index_types().to_vec()),
        )
    });

    let config = config::<B>(!explicit).binds_witness(|witness, case| {
        let function = FunctionToTest::from_index(B::function_index(witness));
        let (index_type, index, _) = bind_position::<B>(function, witness, case);
        let (asset, amount) = unblinded(case.transaction(), index_type, index);
        let mut entry = TxOut::new_fee(amount, asset);

        if !function.is_explicit() {
            (entry.asset, entry.value) = blinded_input(asset, amount);
        }

        Expected::<B>::read(function, &entry).set(witness);
    });

    rejects_with(context, config, calls, |(function, call)| {
        build::<B>(function, call)
    });
}

/// Explicit or confidential inputs and outputs at every position. Only the explicit transaction is
/// mutated: a mutation can empty an output, and the engine then fails to blind it.
fn config<B: Blindable>(explicit: bool) -> FuzzConfig<Case<B>> {
    if explicit {
        FuzzConfig::new(fuzz_tx(Repr::Explicit))
            .mutations(Mutations::none().amounts().layout().everywhere())
    } else {
        FuzzConfig::new(fuzz_tx(Repr::Confidential))
    }
}

/// A call of `function` at an index it can be bound to. The engine blinds outputs with random
/// factors, so a confidential function is bound to inputs only.
fn arb_call(function: FunctionToTest) -> impl Strategy<Value = (IndexType, u32)> {
    let index_types: Vec<IndexType> = function
        .index_types()
        .iter()
        .copied()
        .filter(|index_type| function.is_explicit() || index_type.is_input())
        .collect();

    assert!(
        !index_types.is_empty() || function.index_types().is_empty(),
        "{function:?} reads only outputs, which the engine blinds at random"
    );

    arb_position(index_types)
}

/// Any index on one of `index_types`. The current functions read none, so their index only feeds
/// the bindings.
fn arb_position(index_types: Vec<IndexType>) -> impl Strategy<Value = (IndexType, u32)> {
    let index_types = if index_types.is_empty() {
        vec![IndexType::Input]
    } else {
        index_types
    };

    (select(index_types), 0..=FUZZ_MAX_INDEX)
}

fn build<B: Blindable>(function: FunctionToTest, (index_type, index): (IndexType, u32)) -> Case<B> {
    Case::new(function, index_type, index)
}

/// Moves the index the witness names to where the mutations put that entry. Returns the entry
/// `function` reads, the spent input for the current functions, and the index drawn before the
/// move.
///
/// The engine checks that the contract rejects every witness that breaks a binding, so the index
/// the current functions ignore stays as drawn.
fn bind_position<B: Blindable>(
    function: FunctionToTest,
    witness: &mut Witness<B>,
    case: &FuzzCase<'_>,
) -> (IndexType, u32, u32) {
    let (index_type, index) = B::position(witness);
    let drawn = *index;

    if function.index_types().is_empty() {
        let spent = u32::try_from(case.input_index(PROGRAM as usize)).expect("a small index");

        return (IndexType::Input, spent, drawn);
    }

    let moved = match index_type {
        IndexType::Input => case.input_index(drawn as usize),
        IndexType::Output => case.output_index(drawn as usize),
    };

    *index = u32::try_from(moved).expect("a small index");

    (index_type, *index, drawn)
}

fn read<B: Blindable>(
    function: FunctionToTest,
    case: &FuzzCase<'_>,
    index_type: IndexType,
    index: u32,
) -> Expected<B> {
    Expected::read(function, &txout(case.transaction(), index_type, index))
}
