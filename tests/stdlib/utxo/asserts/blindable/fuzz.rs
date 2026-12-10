use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::sample::select;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::fuzz::{FuzzCase, Mutations};
use simplex::{FuzzMode, TestContext};

use crate::common::fuzz::{FuzzConfig, accepts_with, rejects_with};
use crate::common::utxo_helper::fuzz::{
    MAX_UTXO_INDEX, create_confidential_transaction, create_explicit_transaction,
};
use crate::utxo::asserts::blindable::case::{Blindable, Case, Expected, FunctionToTest, Witness};
use crate::utxo::asserts::tx_utils::{IndexType, PROGRAM, txout};

/// `function` passes on the value of the entry it names, wherever the mutations moved it.
pub fn matches<B: Blindable>(context: &TestContext<FuzzMode>, function: FunctionToTest) {
    // The engine blinds outputs with random factors, so only explicit outputs can be bound.
    let index_types: Vec<IndexType> = function
        .index_types()
        .iter()
        .copied()
        .filter(|index_type| function.is_explicit() || index_type.is_input())
        .collect();

    let config = config::<B>(context, function.is_explicit())
        .requires_witness(move |witness, case| bind::<B>(function, witness, case));

    accepts_with(
        context,
        config,
        arb_position(index_types),
        move |(index_type, index)| Case::<B>::new(function, index_type, index),
    );
}

pub fn explicit_functions_reject_confidential<B: Blindable>(context: &TestContext<FuzzMode>) {
    rejects_other_family::<B>(context, true);
}

pub fn confidential_functions_reject_explicit<B: Blindable>(context: &TestContext<FuzzMode>) {
    rejects_other_family::<B>(context, false);
}

/// Any function of one family on any entry of a transaction made of the other.
fn rejects_other_family<B: Blindable>(context: &TestContext<FuzzMode>, explicit: bool) {
    let functions: Vec<FunctionToTest> = FunctionToTest::ALL
        .into_iter()
        .filter(|function| function.is_explicit() == explicit)
        .collect();

    let calls = select(functions).prop_flat_map(|function| {
        arb_position(function.index_types().to_vec())
            .prop_map(move |(index_type, index)| (function, index_type, index))
    });

    rejects_with(
        context,
        config::<B>(context, !explicit),
        calls,
        |(function, index_type, index)| Case::<B>::new(function, index_type, index),
    );
}

/// Explicit or confidential inputs and outputs at every position.
fn config<B: Blindable>(context: &TestContext<FuzzMode>, explicit: bool) -> FuzzConfig<Case<B>> {
    if explicit {
        FuzzConfig::new(create_explicit_transaction())
            .mutations(Mutations::none().amounts().layout().everywhere())
    } else {
        FuzzConfig::new(create_confidential_transaction(context))
    }
}

/// Any index on one of `index_types`, or the spent input when there are none.
fn arb_position(index_types: Vec<IndexType>) -> BoxedStrategy<(IndexType, u32)> {
    if index_types.is_empty() {
        return Just((IndexType::Input, PROGRAM)).boxed();
    }

    (select(index_types), 0..=MAX_UTXO_INDEX).boxed()
}

/// Moves the index the witness names to where the mutations put that entry, and expects the
/// value there.
fn bind<B: Blindable>(function: FunctionToTest, witness: &mut Witness<B>, case: &FuzzCase<'_>) {
    let (index_type, index) = B::position(witness);
    let moved = match index_type {
        IndexType::Input => case.input_index(*index as usize),
        IndexType::Output => case.output_index(*index as usize),
    };

    *index = u32::try_from(moved).expect("a small index");

    let txout = txout(case.transaction(), index_type, *index);

    Expected::<B>::read(function, &txout).set(witness);
}
