use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::num::UintFuzz;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WideBitOp {
    And = 0,
    Or = 1,
    Eq = 2,
    LeftShift = 3,
    RightShift = 4,
}

/// The operands of a case: two values, or for a shift, the amount and the value it shifts.
#[derive(Clone, Copy, Debug)]
pub enum Operands<T> {
    /// `a` and `b` of `And`, `Or` and `Eq`.
    Values(T, T),
    /// `a` and `b` of `LeftShift` and `RightShift`.
    Shift(u8, T),
}

impl<T: UintFuzz> Operands<T> {
    /// `(first_arg, second_arg)` of the witness.
    pub fn args(self) -> (T, T) {
        match self {
            Operands::Values(a, b) => (a, b),
            Operands::Shift(shift, b) => (T::from(shift), b),
        }
    }
}

impl WideBitOp {
    /// The reference result, computed in Rust, that the test program must match:
    /// * `And`, `Or`: `a & b`, `a | b`.
    /// * `Eq`: `1` if `a == b`, otherwise `0`.
    /// * `LeftShift`, `RightShift`: see [`WideBitOp::apply_shift`].
    pub fn apply<T: UintFuzz>(self, operands: Operands<T>) -> T {
        match (self, operands) {
            (WideBitOp::And, Operands::Values(a, b)) => a & b,
            (WideBitOp::Or, Operands::Values(a, b)) => a | b,
            (WideBitOp::Eq, Operands::Values(a, b)) if a == b => T::ONE,
            (WideBitOp::Eq, Operands::Values(..)) => T::ZERO,
            (WideBitOp::LeftShift | WideBitOp::RightShift, Operands::Shift(shift, b)) => {
                self.apply_shift(shift, b)
            }
            _ => panic!("{self:?} does not take {operands:?}"),
        }
    }

    /// `b` shifted by `shift`; shifting by the width or more gives `0`.
    pub fn apply_shift<T: UintFuzz>(self, shift: u8, b: T) -> T {
        let shift = u32::from(shift);

        match self {
            _ if shift >= T::BITS => T::ZERO,
            WideBitOp::LeftShift => b << shift,
            _ => b >> shift,
        }
    }

    /// Returns how many low bits of [`WideBitOp::apply`]'s result the program checks, so a wrong
    /// `expected` must differ in one of them.
    pub fn result_bits<T: UintFuzz>(self) -> u32 {
        match self {
            WideBitOp::Eq => 1,
            _ => T::BITS,
        }
    }

    pub fn is_shift(self) -> bool {
        matches!(self, WideBitOp::LeftShift | WideBitOp::RightShift)
    }
}

pub trait WideBitCase: DispatchCase + Debug {
    type Uint: UintFuzz;

    /// Builds the case for `op(a, b)` checked against `expected`.
    fn new(op: WideBitOp, a: Self::Uint, b: Self::Uint, expected: Self::Uint) -> Self;

    /// Builds the case for `op(a, b)`, utilizing `unwrap` logic.
    fn without_expected(op: WideBitOp, a: Self::Uint, b: Self::Uint) -> Self;
}

/// The case for `op(operands)`, which checks the program result with a reference impelmentation.
pub fn reference<C: WideBitCase<Uint = T>, T: UintFuzz>(op: WideBitOp, operands: Operands<T>) -> C {
    let (a, b) = operands.args();

    C::new(op, a, b, op.apply(operands))
}

/// The reference result with `bit` flipped, which the program must reject.
pub fn wrong_bit<C: WideBitCase<Uint = T>, T: UintFuzz>(
    op: WideBitOp,
    operands: Operands<T>,
    bit: u32,
) -> C {
    let (a, b) = operands.args();

    C::new(op, a, b, op.apply(operands) ^ (T::ONE << bit))
}

/// The case for `op(operands)` with no `expected`, which the program must fail to `unwrap`.
pub fn missing_expected<C: WideBitCase<Uint = T>, T: UintFuzz>(
    op: WideBitOp,
    operands: Operands<T>,
) -> C {
    let (a, b) = operands.args();

    C::without_expected(op, a, b)
}

/// Stamps the `bit` unit and fuzz tests for a width too wide to check every pair of operands.
/// Each operation gets a module named after its library function.
///
/// In `tests/stdlib/<width>/bit.rs`:
///
/// ```ignore
/// crate::wide_bit_tests!(u128;
///     and: and_128, or: or_128, eq: eq_128,
///     left_shift: left_shift_128, right_shift: right_shift_128,
/// );
/// ```
///
/// The width must implement [`UintFuzz`] (see `uint::num`), and its test program must live at
/// `simplicityhl_std::artifacts::tests::<width>::bit`, with the operations in [`WideBitOp`]
/// order and an `expected: Option<width>` / `expected_bool: bool` witness.
///
/// # Extending
///
/// - **A new width:** implement [`UintFuzz`] for it, create `tests/stdlib/<width>/bit.rs` with
///   its line and declare `mod bit;` in the width's `mod.rs`.
/// - **A new operation in the test program:** add a [`WideBitOp`] variant whose discriminant is
///   its `is_selected(<index>, ..)`, with its reference in `WideBitOp::apply`, then a
///   `<op>: $<op>:ident` to the pattern below and an `@op` line for it.
/// - **A new scenario:** write `fn <name><C: WideBitCase<Uint = T>, T: UintFuzz>(.., op)` in
///   `uint::bit::wide::{unit, fuzz}` and add it to the `@op` lines it applies to.
#[macro_export]
macro_rules! wide_bit_tests {
    (
        $w:ident;
        and: $and:ident, or: $or:ident, eq: $eq:ident,
        left_shift: $left_shift:ident, right_shift: $right_shift:ident $(,)?
    ) => {
        use simplicityhl_std::artifacts::tests::$w::bit::BitProgram;
        use simplicityhl_std::artifacts::tests::$w::bit::derived_bit::{BitArguments, BitWitness};

        use $crate::uint::bit::wide::case::WideBitOp;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: BitWitness,
        }

        impl Case {
            fn witness(op: WideBitOp, a: $w, b: $w, expected: Option<$w>, expected_bool: bool) -> Self {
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

        impl $crate::uint::bit::wide::case::WideBitCase for Case {
            type Uint = $w;

            fn new(op: WideBitOp, a: $w, b: $w, expected: $w) -> Self {
                match op {
                    WideBitOp::Eq => Self::witness(op, a, b, None, expected == 1),
                    _ => Self::witness(op, a, b, Some(expected), false),
                }
            }

            fn without_expected(op: WideBitOp, a: $w, b: $w) -> Self {
                Self::witness(op, a, b, None, false)
            }
        }

        $crate::wide_bit_tests!(@op $w, $and, And;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::wide_bit_tests!(@op $w, $or, Or;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::wide_bit_tests!(@op $w, $eq, Eq;
            unit: [matches_reference, rejects_wrong_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                equal_operands         => equal_operands(),
                one_bit_apart          => one_bit_apart(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::wide_bit_tests!(@op $w, $left_shift, LeftShift;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                within_width           => within_width(),
                by_zero                => by_zero(),
                shift_by_width_or_more => shift_by_width_or_more(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::wide_bit_tests!(@op $w, $right_shift, RightShift;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                within_width           => within_width(),
                by_zero                => by_zero(),
                shift_by_width_or_more => shift_by_width_or_more(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
    };
    (
        @op $w:ident, $name:ident, $op:ident;
        unit: [$($unit:ident),* $(,)?];
        fuzz: [$($fuzz:ident => $scenario:ident()),* $(,)?];
    ) => {
        mod $name {
            use super::Case;

            const OP: $crate::uint::bit::wide::case::WideBitOp =
                $crate::uint::bit::wide::case::WideBitOp::$op;

            $crate::stamp_uint_tests!($w, bit::wide;
                unit: [$($unit(OP)),*];
                fuzz: [$($fuzz => $scenario(OP)),*];
            );
        }
    };
}
