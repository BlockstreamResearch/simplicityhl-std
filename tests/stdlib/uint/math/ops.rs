use std::cmp::Ordering;

use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

use crate::common::uint::CommonOp;
use crate::uint::num::{Arith, UintFuzz};

/// Whether an operation's inputs produce a result: for `Div`, `Fails` is a zero divisor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    Fits,
    Fails,
}

#[derive(Clone, Copy, Debug)]
pub enum Cmp {
    Gt,
    Ge,
}

impl Arith {
    pub fn checked_op(self) -> CommonOp {
        match self {
            Arith::Add => CommonOp::CheckedAdd,
            Arith::Sub => CommonOp::CheckedSub,
            Arith::Mul => CommonOp::CheckedMul,
            Arith::Div => CommonOp::CheckedDiv,
        }
    }

    pub fn safe_op(self) -> CommonOp {
        match self {
            Arith::Add => CommonOp::Add,
            Arith::Sub => CommonOp::Sub,
            Arith::Mul => CommonOp::Mul,
            Arith::Div => CommonOp::Div,
        }
    }

    /// Operands in `domain`. Where the domain has a boundary, the second operand is biased
    /// towards it.
    pub fn inputs<T: UintFuzz>(self, domain: Domain) -> BoxedStrategy<(T, T)> {
        match (self, domain) {
            (Arith::Add, Domain::Fits) => T::arb_any()
                .prop_flat_map(|a| (Just(a), T::arb_range(T::ZERO, T::MAX - a)))
                .boxed(),
            (Arith::Add, Domain::Fails) => T::arb_range(T::ONE, T::MAX)
                .prop_flat_map(|a| (Just(a), T::arb_from(T::MAX - a + T::ONE)))
                .boxed(),
            (Arith::Sub, Domain::Fits) => T::arb_any()
                .prop_flat_map(|a| (Just(a), T::arb_range(T::ZERO, a)))
                .boxed(),
            (Arith::Sub, Domain::Fails) => T::arb_range(T::ZERO, T::MAX - T::ONE)
                .prop_flat_map(|a| (Just(a), T::arb_from(a + T::ONE)))
                .boxed(),
            (Arith::Mul, Domain::Fits) => {
                let below_bound = T::arb_range(T::ZERO, T::MUL_BOUND - T::ONE);
                let both_below_bound = (below_bound.clone(), below_bound).boxed();
                let up_to_max = T::arb_non_zero()
                    .prop_flat_map(|a| (Just(a), T::arb_range(T::ZERO, T::MAX / a)))
                    .boxed();

                both_below_bound.prop_union(up_to_max).boxed()
            }
            (Arith::Mul, Domain::Fails) => T::arb_range(T::ONE + T::ONE, T::MAX)
                .prop_flat_map(|a| (Just(a), T::arb_from(T::MAX / a + T::ONE)))
                .boxed(),
            (Arith::Div, Domain::Fits) => (T::arb_any(), T::arb_non_zero()).boxed(),
            (Arith::Div, Domain::Fails) => (T::arb_any(), Just(T::ZERO)).boxed(),
        }
    }
}

impl Cmp {
    pub fn op(self) -> CommonOp {
        match self {
            Cmp::Gt => CommonOp::Gt,
            Cmp::Ge => CommonOp::Ge,
        }
    }

    pub fn holds<T: Ord>(self, a: T, b: T) -> bool {
        match self {
            Cmp::Gt => a > b,
            Cmp::Ge => a >= b,
        }
    }
}

/// Operands with `a.cmp(&b) == ordering`, biased towards adjacent values.
pub fn ordered_inputs<T: UintFuzz>(ordering: Ordering) -> BoxedStrategy<(T, T)> {
    match ordering {
        Ordering::Greater => T::arb_range(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|b| (T::arb_from(b + T::ONE), Just(b)))
            .boxed(),
        Ordering::Equal => T::arb_any().prop_map(|a| (a, a)).boxed(),
        Ordering::Less => T::arb_range(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|a| (Just(a), T::arb_from(a + T::ONE)))
            .boxed(),
    }
}
