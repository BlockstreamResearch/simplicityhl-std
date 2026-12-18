use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::num::UintFuzz;

/// Matches `is_selected(0, ..)` in each width's `mul_div.simf`.
pub const MUL_DIV_INDEX: u8 = 0;

pub trait MulDivCase: DispatchCase + Debug {
    type Uint: UintFuzz;

    /// Builds the case for `mul_div(a, b, c)` checked against `expected`.
    fn new(a: Self::Uint, b: Self::Uint, c: Self::Uint, expected: Self::Uint) -> Self;
}

/// `floor(a * b / c)`, or `None` if `c` is zero or the quotient does not fit.
pub fn expected_mul_div<T: UintFuzz>(a: T, b: T, c: T) -> Option<T> {
    if c == T::ZERO {
        return None;
    }

    let (high, low) = a.mul_div_wide(b, c);

    (high == T::ZERO).then_some(low)
}

/// What `mul_div` returns without its overflow guard: the low half of the quotient.
pub fn unguarded_mul_div<T: UintFuzz>(a: T, b: T, c: T) -> T {
    a.mul_div_wide(b, c).1
}

pub fn fitting<C: MulDivCase<Uint = T>, T: UintFuzz>(a: T, b: T, c: T) -> C {
    let expected = expected_mul_div(a, b, c).expect("the quotient fits");

    C::new(a, b, c, expected)
}

/// An overflow and a wrong `expected` both fail as `Rejection::Assertion`, so `expected` is the
/// result without the overflow guard: only the guard can reject.
pub fn overflows<C: MulDivCase<Uint = T>, T: UintFuzz>(a: T, b: T, c: T) -> C {
    C::new(a, b, c, unguarded_mul_div(a, b, c))
}

/// Up to u32, `0` is what `jet::divide_{16,32,64}` returns for a zero divisor, so only the
/// zero-divisor guard can reject. For u64 and u128, `div_mod_128` and `div_256` assert a
/// non-zero divisor before dividing, so the result without that guard is not defined and `0` is
/// only a placeholder.
pub fn by_zero<C: MulDivCase<Uint = T>, T: UintFuzz>(a: T, b: T) -> C {
    C::new(a, b, T::ZERO, T::ZERO)
}

/// Stamps the `mul_div` unit and fuzz tests for one width.
///
/// In `tests/stdlib/<width>/mul_div.rs`:
///
/// ```ignore
/// crate::mul_div_tests!(u8);
/// ```
///
/// The width must implement [`UintFuzz`] (see `uint::num`), and its test program must live at
/// `simplicityhl_std::artifacts::tests::<width>::mul_div`. A width with no Rust type of its
/// own names the type it is passed as: `u256 as U256Wrapper`.
///
/// # Extending
///
/// - **A new width:** implement [`UintFuzz`] for it in `uint::num`, create
///   `tests/stdlib/<width>/mul_div.rs` with the line above and declare `mod mul_div;` in the
///   width's `mod.rs`.
/// - **A unit test:** write a generic function in `uint::mul_div::unit`, building cases with
///   `fitting`, `overflows` or `by_zero`, and add its name to `unit` below.
/// - **A fuzz test:** write a generic function in `uint::mul_div::fuzz` and add
///   `<name> => <scenario>()` to `fuzz` below. For a reject test, `expected` must be the result
///   without the guard under test, as in `overflows`, so nothing else can reject.
#[macro_export]
macro_rules! mul_div_tests {
    ($w:ident) => {
        $crate::mul_div_tests!($w as $w);
    };
    ($w:ident as $t:ty) => {
        use simplicityhl_std::artifacts::tests::$w::mul_div::MulDivProgram;
        use simplicityhl_std::artifacts::tests::$w::mul_div::derived_mul_div::{
            MulDivArguments, MulDivWitness,
        };

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: MulDivWitness,
        }

        impl $crate::common::case::DispatchCase for Case {
            type Program = MulDivProgram;

            const PROGRAM_NAME: &'static str = concat!(stringify!($w), "::mul_div");

            fn arguments() -> MulDivArguments {
                MulDivArguments {}
            }

            fn into_witness(self) -> MulDivWitness {
                self.witness
            }

            fn program() -> MulDivProgram {
                MulDivProgram::new(Self::arguments())
            }
        }

        impl $crate::uint::mul_div::case::MulDivCase for Case {
            type Uint = $t;

            #[allow(clippy::useless_conversion)]
            fn new(a: $t, b: $t, c: $t, expected: $t) -> Self {
                Case {
                    witness: MulDivWitness {
                        function_index: $crate::uint::mul_div::case::MUL_DIV_INDEX,
                        first_arg: a.into(),
                        second_arg: b.into(),
                        third_arg: c.into(),
                        expected: Some(expected.into()),
                    },
                }
            }
        }

        $crate::stamp_uint_tests!($t, mul_div;
            unit: [
                product_fits, rounds_down, intermediate_overflow,
                rejects_result_overflow, rejects_div_by_zero, rejects_wrong_expected,
            ];
            fuzz: [
                fitting                 => fitting(),
                product_fits            => product_fits(),
                intermediate_overflow   => intermediate_overflow(),
                rejects_result_overflow => rejects_result_overflow(),
                rejects_div_by_zero     => rejects_div_by_zero(),
            ];
        );
    };
}
