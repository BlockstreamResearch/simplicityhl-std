use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::num::UintFuzz;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComparisonOp {
    IsZero = 0,
    Lt = 1,
    Le = 2,
}

impl ComparisonOp {
    pub fn holds<T: UintFuzz>(self, a: T, b: T) -> bool {
        match self {
            ComparisonOp::IsZero => a == T::ZERO,
            ComparisonOp::Lt => a < b,
            ComparisonOp::Le => a <= b,
        }
    }
}

pub trait ComparisonCase: DispatchCase + Debug {
    type Uint: UintFuzz;

    /// Builds the case for `op(a, b)` checked against `expected`.
    fn new(op: ComparisonOp, a: Self::Uint, b: Self::Uint, expected: bool) -> Self;
}

/// The case for `op(a, b)` checked against the reference result.
pub fn reference<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp, a: T, b: T) -> C {
    C::new(op, a, b, op.holds(a, b))
}

/// The case for `op(a, b)` checked against the opposite of the reference result.
pub fn negated<C: ComparisonCase<Uint = T>, T: UintFuzz>(op: ComparisonOp, a: T, b: T) -> C {
    C::new(op, a, b, !op.holds(a, b))
}

/// Stamps the `comparison` unit and fuzz tests for one width. Each operation gets a module
/// named after its library function.
///
/// In `tests/stdlib/<width>/comparison.rs`:
///
/// ```ignore
/// crate::comparison_tests!(u128; is_zero: is_zero_128, lt: lt_128, le: le_128);
/// ```
///
/// The width must implement [`UintFuzz`] (see `uint::num`), and its test program must live at
/// `simplicityhl_std::artifacts::tests::<width>::comparison`, with the operations in
/// [`ComparisonOp`] order and an `expected_bool: bool` witness. A width with no Rust type of
/// its own names the type it is passed as: `u256 as U256Wrapper`.
///
/// # Extending
///
/// - **A new width:** implement [`UintFuzz`] for it, create
///   `tests/stdlib/<width>/comparison.rs` with its line and declare `mod comparison;` in the
///   width's `mod.rs`.
/// - **A new operation in the test program:** add a [`ComparisonOp`] variant whose
///   discriminant is its `is_selected(<index>, ..)`, with its reference in
///   `ComparisonOp::holds`, then a `<op>: $<op>:ident` to the pattern below and an `@op` line.
/// - **A new scenario:** write `fn <name><C: ComparisonCase<Uint = T>, T: UintFuzz>(.., op)` in
///   `uint::comparison::{unit, fuzz}` and add it to the `@op` lines it applies to.
#[macro_export]
macro_rules! comparison_tests {
    ($w:ident; $($rest:tt)*) => {
        $crate::comparison_tests!($w as $w; $($rest)*);
    };
    ($w:ident as $t:ty; is_zero: $is_zero:ident, lt: $lt:ident, le: $le:ident $(,)?) => {
        use simplicityhl_std::artifacts::tests::$w::comparison::ComparisonProgram;
        use simplicityhl_std::artifacts::tests::$w::comparison::derived_comparison::{
            ComparisonArguments, ComparisonWitness,
        };

        use $crate::uint::comparison::case::ComparisonOp;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: ComparisonWitness,
        }

        impl $crate::common::case::DispatchCase for Case {
            type Program = ComparisonProgram;

            const PROGRAM_NAME: &'static str = concat!(stringify!($w), "::comparison");

            fn arguments() -> ComparisonArguments {
                ComparisonArguments {}
            }

            fn into_witness(self) -> ComparisonWitness {
                self.witness
            }

            fn program() -> ComparisonProgram {
                ComparisonProgram::new(Self::arguments())
            }
        }

        impl $crate::uint::comparison::case::ComparisonCase for Case {
            type Uint = $t;

            #[allow(clippy::useless_conversion)]
            fn new(op: ComparisonOp, a: $t, b: $t, expected: bool) -> Self {
                Case {
                    witness: ComparisonWitness {
                        function_index: op as u8,
                        first_arg: a.into(),
                        second_arg: b.into(),
                        expected_bool: expected,
                    },
                }
            }
        }

        $crate::comparison_tests!(@op $t, $is_zero, IsZero;
            unit: [matches_reference, rejects_wrong_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                zero                   => zero(),
                non_zero               => non_zero(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::comparison_tests!(@op $t, $lt, Lt;
            unit: [matches_reference, rejects_wrong_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                less                   => ordered(Less),
                equal                  => ordered(Equal),
                greater                => ordered(Greater),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::comparison_tests!(@op $t, $le, Le;
            unit: [matches_reference, rejects_wrong_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                less                   => ordered(Less),
                equal                  => ordered(Equal),
                greater                => ordered(Greater),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
    };
    (
        @op $t:ty, $name:ident, $op:ident;
        unit: [$($unit:ident),* $(,)?];
        fuzz: [$($fuzz:ident => $scenario:ident($($arg:ident)?)),* $(,)?];
    ) => {
        mod $name {
            #[allow(unused_imports)]
            use std::cmp::Ordering::{Equal, Greater, Less};

            use super::Case;

            const OP: $crate::uint::comparison::case::ComparisonOp =
                $crate::uint::comparison::case::ComparisonOp::$op;

            $crate::stamp_uint_tests!($t, comparison;
                unit: [$($unit(OP)),*];
                fuzz: [$($fuzz => $scenario($($arg,)? OP)),*];
            );
        }
    };
}
