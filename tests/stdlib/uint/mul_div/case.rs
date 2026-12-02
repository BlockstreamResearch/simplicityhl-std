use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::math::TestUintFuzz;

/// Matches `is_selected(0, ..)` in each width's `mul_div.simf`.
pub const MUL_DIV_INDEX: u8 = 0;

/// A width that `mul_div` is tested for, with the double-width arithmetic the expectations need.
pub trait MulDivUint: TestUintFuzz + From<u8> {
    /// `self * rhs` as `(high, low)` halves.
    fn mul_wide(self, rhs: Self) -> (Self, Self);

    /// `self * rhs / divisor` as `(high, low)` halves.
    fn mul_div_wide(self, rhs: Self, divisor: Self) -> (Self, Self);
}

macro_rules! impl_mul_div_uint {
    ($($t:ty => $wide:ty),+ $(,)?) => {
        $(
            impl MulDivUint for $t {
                fn mul_wide(self, rhs: Self) -> (Self, Self) {
                    let product = <$wide>::from(self) * <$wide>::from(rhs);

                    ((product >> <$t>::BITS) as $t, product as $t)
                }

                fn mul_div_wide(self, rhs: Self, divisor: Self) -> (Self, Self) {
                    let quotient = <$wide>::from(self) * <$wide>::from(rhs) / <$wide>::from(divisor);

                    ((quotient >> <$t>::BITS) as $t, quotient as $t)
                }
            }
        )+
    };
}

impl_mul_div_uint!(u8 => u16, u16 => u32, u32 => u64, u64 => u128);

pub trait MulDivCase: DispatchCase + Debug {
    type Uint: MulDivUint;

    /// Builds the case for `mul_div(a, b, c)` checked against `expected`.
    fn new(a: Self::Uint, b: Self::Uint, c: Self::Uint, expected: Self::Uint) -> Self;
}

/// `floor(a * b / c)`, or `None` if `c` is zero or the quotient does not fit.
pub fn expected_mul_div<T: MulDivUint>(a: T, b: T, c: T) -> Option<T> {
    if c == T::ZERO {
        return None;
    }

    let (high, low) = a.mul_div_wide(b, c);

    (high == T::ZERO).then_some(low)
}

/// What `mul_div` returns without its overflow guard: the low half of the quotient.
pub fn unguarded_mul_div<T: MulDivUint>(a: T, b: T, c: T) -> T {
    a.mul_div_wide(b, c).1
}

pub fn fitting<C: MulDivCase<Uint = T>, T: MulDivUint>(a: T, b: T, c: T) -> C {
    let expected = expected_mul_div(a, b, c).expect("the quotient fits");

    C::new(a, b, c, expected)
}

/// An overflow and a wrong `expected` both fail as `AssertFailed`, so `expected` is the
/// result without the overflow guard: only the guard can reject.
pub fn overflows<C: MulDivCase<Uint = T>, T: MulDivUint>(a: T, b: T, c: T) -> C {
    C::new(a, b, c, unguarded_mul_div(a, b, c))
}

/// Up to u32, `0` is what `jet::divide_{16,32,64}` returns for a zero divisor, so only the
/// zero-divisor guard can reject. For u64, `div_mod_128` asserts a non-zero divisor before
/// dividing, so the result without that guard is not defined and `0` is only a placeholder.
pub fn by_zero<C: MulDivCase<Uint = T>, T: MulDivUint>(a: T, b: T) -> C {
    C::new(a, b, T::ZERO, T::ZERO)
}

/// Stamps the `mul_div` unit and fuzz tests for one width.
///
/// # Usage
///
/// In `tests/stdlib/<width>/mul_div.rs`:
///
/// ```ignore
/// crate::mul_div_tests!(u8);
/// ```
///
/// The width must implement [`MulDivUint`], and its test program must live at
/// `simplicityhl_std::artifacts::tests::<width>::mul_div`.
///
/// # How to expand it
///
/// **Add a scenario:** write a generic function in `uint::mul_div::unit` (a `#[test]`) or
/// `uint::mul_div::fuzz` (a `#[simplex::fuzz]`), then add its name to the matching list in
/// the `@tests` invocation below. Every width that calls the macro gets it.
#[macro_export]
macro_rules! mul_div_tests {
    ($t:ident) => {
        use simplicityhl_std::artifacts::tests::$t::mul_div::MulDivProgram;
        use simplicityhl_std::artifacts::tests::$t::mul_div::derived_mul_div::{
            MulDivArguments, MulDivWitness,
        };

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: MulDivWitness,
        }

        impl $crate::common::case::DispatchCase for Case {
            type Program = MulDivProgram;

            const PROGRAM_NAME: &'static str = concat!(stringify!($t), "::mul_div");

            fn arguments() -> MulDivArguments {
                MulDivArguments {}
            }

            fn into_witness(self) -> MulDivWitness {
                self.witness
            }
        }

        impl $crate::uint::mul_div::case::MulDivCase for Case {
            type Uint = $t;

            fn new(a: $t, b: $t, c: $t, expected: $t) -> Self {
                Case {
                    witness: MulDivWitness {
                        function_index: $crate::uint::mul_div::case::MUL_DIV_INDEX,
                        first_arg: a,
                        second_arg: b,
                        third_arg: c,
                        expected: Some(expected),
                    },
                }
            }
        }

        $crate::mul_div_tests!(@tests $t;
            unit: product_fits rounds_down intermediate_overflow
                  rejects_result_overflow rejects_div_by_zero rejects_wrong_expected;
            fuzz: fitting product_fits intermediate_overflow
                  rejects_result_overflow rejects_div_by_zero;
        );
    };
    (@tests $t:ident;
        unit: $($unit:ident)+;
        fuzz: $($fuzz:ident)+;
    ) => {
        mod unit {
            $(
                #[test]
                fn $unit() {
                    $crate::uint::mul_div::unit::$unit::<super::Case, $t>();
                }
            )+
        }

        mod fuzz {
            $(
                #[simplex::fuzz]
                fn $fuzz(context: simplex::TestContext<simplex::FuzzMode>) {
                    $crate::uint::mul_div::fuzz::$fuzz::<super::Case, $t>(&context);
                }
            )+
        }
    };
}
