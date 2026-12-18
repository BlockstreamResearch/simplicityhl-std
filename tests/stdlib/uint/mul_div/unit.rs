use simplex::Rejection;
use simplex::elements::{TestContext, UnitMode};

use crate::uint::num::UintFuzz;

use super::case::{MulDivCase, by_zero, fitting, overflows};

pub fn product_fits<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    // (2^(n/2) - 1) * (2^(n/2) + 1) = 2^n - 1: the largest product that fits exactly.
    let (below, above) = (T::MUL_BOUND - T::ONE, T::MUL_BOUND + T::ONE);

    fitting::<C, T>(T::MAX, T::ONE, T::ONE).accepts(ctx);
    fitting::<C, T>(T::ZERO, T::MAX, T::ONE).accepts(ctx);
    fitting::<C, T>(T::MAX, T::ZERO, T::MAX).accepts(ctx);
    fitting::<C, T>(below, above, T::ONE).accepts(ctx);
    fitting::<C, T>(below, above, T::from(3)).accepts(ctx);
}

pub fn rounds_down<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(T::from(7), T::ONE, T::from(2), T::from(3)).accepts(ctx);
    C::new(T::ONE, T::ONE, T::MAX, T::ZERO).accepts(ctx);
}

pub fn intermediate_overflow<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(T::MAX, T::MAX, T::MAX, T::MAX).accepts(ctx);
    C::new(T::MAX, T::from(2), T::from(2), T::MAX).accepts(ctx);
    fitting::<C, T>(T::MAX, T::MAX - T::ONE, T::MAX - T::ONE).accepts(ctx);
}

pub fn rejects_result_overflow<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    overflows::<C, T>(T::MAX, T::from(2), T::ONE).rejects(ctx, Rejection::Assertion);
    overflows::<C, T>(T::MAX, T::MAX, T::MAX - T::ONE).rejects(ctx, Rejection::Assertion);
}

pub fn rejects_div_by_zero<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    by_zero::<C, T>(T::ONE, T::ONE).rejects(ctx, Rejection::Assertion);
    by_zero::<C, T>(T::ZERO, T::ZERO).rejects(ctx, Rejection::Assertion);
}

pub fn rejects_wrong_expected<C: MulDivCase<Uint = T>, T: UintFuzz>(ctx: &TestContext<UnitMode>) {
    C::new(T::from(6), T::from(7), T::from(2), T::from(20)).rejects(ctx, Rejection::Assertion);
    C::new(T::from(6), T::from(7), T::from(2), T::from(22)).rejects(ctx, Rejection::Assertion);
}
