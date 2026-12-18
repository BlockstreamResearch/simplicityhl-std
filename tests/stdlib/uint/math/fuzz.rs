use std::cmp::Ordering;

use simplex::elements::{FuzzMode, TestContext};

use crate::common::fuzz::{accepts, rejects};
use crate::uint::num::{Arith, UintFuzz};

use super::case::MathCase;
use super::ops::{Cmp, Domain, ordered_inputs};

/// The checked variant returns the reference result, `Some` or `None`.
pub fn checked<C: MathCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    op: Arith,
    domain: Domain,
) {
    accepts(context, op.inputs::<T>(domain), move |(a, b)| {
        C::new(op.checked_op(), a, b, reference(op, domain, a, b))
    });
}

pub fn safe_fits<C: MathCase<Uint = T>, T: UintFuzz>(context: &TestContext<FuzzMode>, op: Arith) {
    accepts(context, op.inputs::<T>(Domain::Fits), move |(a, b)| {
        C::new(op.safe_op(), a, b, reference(op, Domain::Fits, a, b))
    });
}

/// The fuzzer only sees that a case was rejected, not why. `expected` is what the safe
/// variant would return without its guard, so a wrong value cannot cause the rejection and
/// only the guard can.
pub fn safe_fails<C: MathCase<Uint = T>, T: UintFuzz>(context: &TestContext<FuzzMode>, op: Arith) {
    rejects(context, op.inputs::<T>(Domain::Fails), move |(a, b)| {
        reference(op, Domain::Fails, a, b);

        C::new(op.safe_op(), a, b, Some(T::unguarded(op, a, b)))
    });
}

pub fn compare<C: MathCase<Uint = T>, T: UintFuzz>(
    context: &TestContext<FuzzMode>,
    cmp: Cmp,
    ordering: Ordering,
) {
    accepts(context, ordered_inputs::<T>(ordering), move |(a, b)| {
        assert_eq!(a.cmp(&b), ordering, "{a:?} and {b:?} are not {ordering:?}");

        C::new(cmp.op(), a, b, cmp.holds(a, b).then_some(T::ZERO))
    });
}

/// The reference result, checked against the domain the inputs were drawn from, so a
/// strategy that strays outside it fails loudly instead of testing the wrong thing.
fn reference<T: UintFuzz>(op: Arith, domain: Domain, a: T, b: T) -> Option<T> {
    let result = T::checked(op, a, b);

    assert_eq!(
        result.is_some(),
        domain == Domain::Fits,
        "{op:?}({a:?}, {b:?}) is outside {domain:?}"
    );

    result
}
