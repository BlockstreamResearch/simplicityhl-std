use std::fmt::Debug;
use std::panic::{self, AssertUnwindSafe};

use simplex::elements::{TestContext, UnitMode};
use simplex::{Outcome, Rejection};

use crate::common::case::DispatchCase;
use crate::common::unit::check_in;
use crate::uint::num::UintFuzz;

/// Checks `cases` against one build of the program. Building it costs several times more than
/// running a case, which adds up in exhaustive tests.
pub fn check_all<C: DispatchCase + Debug>(
    ctx: &TestContext<UnitMode>,
    cases: impl IntoIterator<Item = (C, Outcome)>,
) {
    let program = C::program();

    for (case, expect) in cases {
        let description = format!("{case:?}");
        let tx = case.unit_tx();

        let result = panic::catch_unwind(AssertUnwindSafe(|| {
            check_in(ctx, program.as_ref(), case.into_witness(), tx, expect);
        }));

        if let Err(panic) = result {
            eprintln!("failing case, expected {expect:?}: {description}");
            panic::resume_unwind(panic);
        }
    }
}

/// Checks that every case passes.
pub fn accepted<C: DispatchCase + Debug>(
    ctx: &TestContext<UnitMode>,
    cases: impl IntoIterator<Item = C>,
) {
    check_all(ctx, cases.into_iter().map(|case| (case, Outcome::Accepted)));
}

/// Checks that every case fails an assertion.
pub fn rejected<C: DispatchCase + Debug>(
    ctx: &TestContext<UnitMode>,
    cases: impl IntoIterator<Item = C>,
) {
    let assertion = Outcome::Rejected(Rejection::Assertion);

    check_all(ctx, cases.into_iter().map(|case| (case, assertion)));
}

/// The largest domain, in bits, that the tests check value by value and bit by bit.
pub const EXHAUSTIVE_BITS: u32 = 4;

/// All of `low..=high` if it spans at most `2^EXHAUSTIVE_BITS` values, otherwise both ends and
/// their neighbours.
pub fn samples<T: UintFuzz>(low: T, high: T) -> impl Iterator<Item = T> {
    let mut values = vec![low];

    if high - low > T::max_of(EXHAUSTIVE_BITS) {
        values.extend([low + T::ONE, high - T::ONE, high]);
    } else {
        while let Some(&last) = values.last()
            && last < high
        {
            values.push(last + T::ONE);
        }
    }

    values.into_iter()
}

/// Every value of a `bits`-wide type if it has at most `2^EXHAUSTIVE_BITS`, otherwise the
/// [`samples`] ends plus both sides of the top bit and of the boundary between the halves,
/// where the limbs of a type built from two narrower ones meet.
pub fn edges<T: UintFuzz>(bits: u32) -> Vec<T> {
    let max = T::max_of(bits);
    let mut values: Vec<T> = samples(T::ZERO, max).collect();

    if bits > EXHAUSTIVE_BITS {
        let low_half = T::max_of(bits / 2);
        let below_top_bit = max >> 1;

        values.extend([
            low_half,
            low_half + T::ONE,
            max ^ low_half,
            below_top_bit,
            below_top_bit + T::ONE,
        ]);
        values.sort_unstable();
        values.dedup();
    }

    values
}

/// Every ordered pair of [`edges`].
pub fn edge_pairs<T: UintFuzz>(bits: u32) -> impl Iterator<Item = (T, T)> {
    let values = edges::<T>(bits);

    values
        .clone()
        .into_iter()
        .flat_map(move |a| values.clone().into_iter().map(move |b| (a, b)))
}
