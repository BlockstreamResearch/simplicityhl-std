use std::fmt::Debug;

use crate::common::case::DispatchCase;

#[derive(Clone, Copy, Debug)]
pub enum BitOp {
    And = 0,
    Or = 1,
    Eq = 2,
}

impl BitOp {
    pub fn apply(self, a: u8, b: u8) -> u8 {
        match self {
            BitOp::And => a & b,
            BitOp::Or => a | b,
            BitOp::Eq => u8::from(a == b),
        }
    }

    pub fn result_bits(self, operand_bits: u32) -> u32 {
        match self {
            BitOp::And | BitOp::Or => operand_bits,
            BitOp::Eq => 1,
        }
    }
}

/// A case of a width's `bit` test program. Operands are passed as `u8`.
pub trait BitCase: DispatchCase + Debug {
    const BITS: u32;

    /// Builds the case for `op(a, b)` checked against `expected`.
    fn new(op: BitOp, a: u8, b: u8, expected: u8) -> Self;

    /// Builds the case for `op(a, b)`, utilizing `unwrap` logic.
    fn without_expected(op: BitOp, a: u8, b: u8) -> Self;
}

/// Stamps the `bit` unit tests for a width too narrow for fuzzing to add anything: they check
/// every pair of operands. Each operation gets a module named after its library function.
///
/// In `tests/stdlib/<width>/bit.rs`:
///
/// ```ignore
/// crate::bit_tests!(u2; and: and_2, or: or_2, eq: eq_2);
/// ```
///
/// The test program must live at `simplicityhl_std::artifacts::tests::<width>::bit`.
///
/// # Extending
///
/// - **A new operation in the test program** (say `xor`): add a [`BitOp`] variant whose
///   discriminant is its `is_selected(<index>, ..)`, with its reference in `BitOp::apply` and
///   its result width in `BitOp::result_bits`. Then add `xor: $xor:ident` to the pattern below,
///   an `@op` line for it and `xor: xor_<bits>` to every width's invocation.
/// - **A new width:** only `u1`, `u2` or `u4` (4 bits or fewer). Every scenario runs the
///   program once per operand pair, and there are 2^(2 * bits) pairs: 16 for `u2`, 256 for `u4`.
/// - **A new scenario:** write `fn <name><C: BitCase>(op: BitOp)` in `uint::bit::unit`, then
///   add `<name>` to the `@op` lists below of the operations it applies to. For example,
///   `commutes`, checking that `op(a, b)` and `op(b, a)` give the same result, applies to all
///   three: add it to the `And`, `Or` and `Eq` lists.
#[macro_export]
macro_rules! bit_tests {
    ($w:ident; and: $and:ident, or: $or:ident, eq: $eq:ident) => {
        use simplicityhl_std::artifacts::tests::$w::bit::BitProgram;
        use simplicityhl_std::artifacts::tests::$w::bit::derived_bit::{BitArguments, BitWitness};

        use $crate::uint::bit::case::BitOp;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: BitWitness,
        }

        impl $crate::common::case::DispatchCase for Case {
            type Program = BitProgram;

            const PROGRAM_NAME: &'static str = concat!(stringify!($w), "::bit");

            fn arguments() -> BitArguments {
                BitArguments {}
            }

            fn into_witness(self) -> BitWitness {
                self.witness
            }
        }

        impl $crate::uint::bit::case::BitCase for Case {
            const BITS: u32 = $crate::uint::num::bits_of(stringify!($w));

            fn new(op: BitOp, a: u8, b: u8, expected: u8) -> Self {
                let (expected, expected_bool) = match op {
                    BitOp::And | BitOp::Or => (Some(expected), false),
                    BitOp::Eq => (None, expected == 1),
                };

                Case {
                    witness: BitWitness {
                        function_index: op as u8,
                        first_arg: a,
                        second_arg: b,
                        expected,
                        expected_bool,
                    },
                }
            }

            fn without_expected(op: BitOp, a: u8, b: u8) -> Self {
                Case {
                    witness: BitWitness {
                        function_index: op as u8,
                        first_arg: a,
                        second_arg: b,
                        expected: None,
                        expected_bool: false,
                    },
                }
            }
        }

        $crate::bit_tests!(@op $and, And, [
            matches_reference,
            rejects_wrong_expected,
            rejects_missing_expected,
        ]);
        $crate::bit_tests!(@op $or, Or, [
            matches_reference,
            rejects_wrong_expected,
            rejects_missing_expected,
        ]);
        $crate::bit_tests!(@op $eq, Eq, [matches_reference, rejects_wrong_expected]);
    };
    (@op $name:ident, $op:ident, [$($scenario:ident),* $(,)?]) => {
        mod $name {
            mod unit {
                $(
                    #[test]
                    fn $scenario() {
                        $crate::uint::bit::unit::$scenario::<super::super::Case>(
                            $crate::uint::bit::case::BitOp::$op,
                        );
                    }
                )*
            }
        }
    };
}
