use simplex::Rejection;
use simplex::elements::{FinalTransaction, TestContext, UnitMode};

use crate::common::case::DispatchCase;
use crate::utxo::blindable::case::{Blindable, Case, Expected, FunctionToTest};
use crate::utxo::tx_utils::{
    CONFIDENTIAL, EXPLICIT, IndexType, MISSING, PROGRAM, Repr, reference_tx, txout,
};

/// `function` passes on every entry it reads in a representation it accepts.
pub fn accepts<B: Blindable>(ctx: &TestContext<UnitMode>, function: FunctionToTest) {
    for (tx, index_type, index) in entries(function, accepted::<B>(function)) {
        let expected = read::<B>(function, &tx, index_type, index);

        Case::<B>::new(function, index_type, index)
            .expect(expected)
            .in_tx(tx)
            .accepts(ctx);
    }
}

/// `function` fails the comparison against a value one component off, and against the value of
/// another entry: the output at an input's index and the other way round, or another input for
/// the current functions.
pub fn rejects_wrong_value<B: Blindable>(ctx: &TestContext<UnitMode>, function: FunctionToTest) {
    let (tx, baseline) = baseline(function);

    let targets: Vec<_> = match function.index_types() {
        [] => vec![((IndexType::Input, PROGRAM), (IndexType::Input, baseline))],
        index_types => index_types
            .iter()
            .map(|&index_type| ((index_type, baseline), (index_type.other(), baseline)))
            .collect(),
    };

    for ((index_type, index), (other_type, other_index)) in targets {
        let value = read::<B>(function, &tx, index_type, index);
        let other = read::<B>(function, &tx, other_type, other_index);

        for wrong in value.wrong().into_iter().chain([other]) {
            Case::<B>::new(function, index_type, index)
                .expect(wrong)
                .in_tx(tx.clone())
                .rejects(ctx, Rejection::Assertion);
        }
    }
}

/// `function` fails before comparing on an entry in a representation it does not accept.
pub fn rejects_other_repr<B: Blindable>(ctx: &TestContext<UnitMode>, function: FunctionToTest) {
    let (tx, baseline) = baseline(function);

    let index_type = function
        .index_types()
        .first()
        .copied()
        .unwrap_or(IndexType::Input);

    let expected = read::<B>(function, &tx, index_type, baseline);

    let rejected: Vec<Repr> = Repr::ALL
        .into_iter()
        .filter(|repr| !accepted::<B>(function).contains(repr))
        .collect();

    for (tx, index_type, index) in entries(function, &rejected) {
        Case::<B>::new(function, index_type, index)
            .expect(expected)
            .in_tx(tx)
            .rejects(ctx, Rejection::Unwrap);
    }
}

/// `function` fails before comparing on an index past the last entry.
pub fn rejects_missing_index<B: Blindable>(ctx: &TestContext<UnitMode>, function: FunctionToTest) {
    let (tx, baseline) = baseline(function);

    for &index_type in function.index_types() {
        let expected = read::<B>(function, &tx, index_type, baseline);

        for index in [index_type.count(), MISSING] {
            Case::<B>::new(function, index_type, index)
                .expect(expected)
                .in_tx(tx.clone())
                .rejects(ctx, Rejection::Unwrap);
        }
    }
}

fn accepted<B: Blindable>(function: FunctionToTest) -> &'static [Repr] {
    if function.is_explicit() {
        B::EXPLICIT
    } else {
        B::CONFIDENTIAL
    }
}

/// Returns the transaction and the input-output index whose explicitness matches `function`.
fn baseline(function: FunctionToTest) -> (FinalTransaction, u32) {
    if function.is_explicit() {
        (reference_tx(Repr::Explicit), EXPLICIT)
    } else {
        (reference_tx(Repr::Confidential), CONFIDENTIAL)
    }
}

/// The entries `function` reads in one of `reprs`, each with the transaction to run it in: by
/// index in `reference_tx(Repr::Explicit)`, or the spent input of `reference_tx(repr)`.
fn entries(function: FunctionToTest, reprs: &[Repr]) -> Vec<(FinalTransaction, IndexType, u32)> {
    let entries: Vec<_> = match function.index_types() {
        [] => reprs
            .iter()
            .map(|&repr| (reference_tx(repr), IndexType::Input, PROGRAM))
            .collect(),
        index_types => {
            let tx = reference_tx(Repr::Explicit);

            index_types
                .iter()
                .flat_map(|&index_type| {
                    index_type
                        .indices(reprs)
                        .into_iter()
                        .map(move |i| (index_type, i))
                })
                .map(|(index_type, index)| (tx.clone(), index_type, index))
                .collect()
        }
    };

    assert!(
        !entries.is_empty(),
        "{function:?} reads no entry in {reprs:?}"
    );
    entries
}

fn read<B: Blindable>(
    function: FunctionToTest,
    tx: &FinalTransaction,
    index_type: IndexType,
    index: u32,
) -> Expected<B> {
    Expected::read(function, &txout(tx, index_type, index))
}
