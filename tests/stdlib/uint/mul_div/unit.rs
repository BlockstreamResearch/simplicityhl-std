use crate::common::core::Expect::AssertFailed;
use crate::uint::num::UintFuzz;

use super::case::{MulDivCase, by_zero, fitting, overflows};

pub fn product_fits<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    // (2^(n/2) - 1) * (2^(n/2) + 1) = 2^n - 1: the largest product that fits exactly.
    let (below, above) = (T::MUL_BOUND - T::ONE, T::MUL_BOUND + T::ONE);

    fitting::<C, T>(T::MAX, T::ONE, T::ONE).accepts();
    fitting::<C, T>(T::ZERO, T::MAX, T::ONE).accepts();
    fitting::<C, T>(T::MAX, T::ZERO, T::MAX).accepts();
    fitting::<C, T>(below, above, T::ONE).accepts();
    fitting::<C, T>(below, above, T::from(3)).accepts();
}

pub fn rounds_down<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    C::new(T::from(7), T::ONE, T::from(2), T::from(3)).accepts();
    C::new(T::ONE, T::ONE, T::MAX, T::ZERO).accepts();
}

pub fn intermediate_overflow<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    C::new(T::MAX, T::MAX, T::MAX, T::MAX).accepts();
    C::new(T::MAX, T::from(2), T::from(2), T::MAX).accepts();
    fitting::<C, T>(T::MAX, T::MAX - T::ONE, T::MAX - T::ONE).accepts();
}

pub fn rejects_result_overflow<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    overflows::<C, T>(T::MAX, T::from(2), T::ONE).rejects(AssertFailed);
    overflows::<C, T>(T::MAX, T::MAX, T::MAX - T::ONE).rejects(AssertFailed);
}

pub fn rejects_div_by_zero<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    by_zero::<C, T>(T::ONE, T::ONE).rejects(AssertFailed);
    by_zero::<C, T>(T::ZERO, T::ZERO).rejects(AssertFailed);
}

pub fn rejects_wrong_expected<C: MulDivCase<Uint = T>, T: UintFuzz>() {
    C::new(T::from(6), T::from(7), T::from(2), T::from(20)).rejects(AssertFailed);
    C::new(T::from(6), T::from(7), T::from(2), T::from(22)).rejects(AssertFailed);
}
