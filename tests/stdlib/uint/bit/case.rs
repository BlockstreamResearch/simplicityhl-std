use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::num::UintFuzz;

/// The operations of a `bit` test program, in the order of their `is_selected(<index>, ..)`.
/// Narrow widths have no shifts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitOp {
    And = 0,
    Or = 1,
    Eq = 2,
    LeftShift = 3,
    RightShift = 4,
}

/// The operands of a case: two values, or for a shift, the amount and the value it shifts.
#[derive(Clone, Copy, Debug)]
pub enum Operands<T> {
    Values(T, T),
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

impl BitOp {
    /// The reference result on a `bits`-wide type, with `Eq` as `1` or `0`. A shift by `bits`
    /// or more gives `0`.
    pub fn apply<T: UintFuzz>(self, operands: Operands<T>, bits: u32) -> T {
        match (self, operands) {
            (BitOp::And, Operands::Values(a, b)) => a & b,
            (BitOp::Or, Operands::Values(a, b)) => a | b,
            (BitOp::Eq, Operands::Values(a, b)) if a == b => T::ONE,
            (BitOp::Eq, Operands::Values(..)) => T::ZERO,
            (BitOp::LeftShift | BitOp::RightShift, Operands::Shift(shift, _))
                if u32::from(shift) >= bits =>
            {
                T::ZERO
            }
            (BitOp::LeftShift, Operands::Shift(shift, b)) => {
                (b << u32::from(shift)) & T::max_of(bits)
            }
            (BitOp::RightShift, Operands::Shift(shift, b)) => b >> u32::from(shift),
            _ => panic!("{self:?} does not take {operands:?}"),
        }
    }

    /// How many low bits of the result the program checks, so a wrong `expected` must differ
    /// in one of them.
    pub fn result_bits(self, bits: u32) -> u32 {
        match self {
            BitOp::Eq => 1,
            _ => bits,
        }
    }

    pub fn is_shift(self) -> bool {
        matches!(self, BitOp::LeftShift | BitOp::RightShift)
    }
}

pub trait BitCase: DispatchCase + Debug {
    /// The Rust type operands are passed as: `u8` for `u2` and `u4`, `U256Wrapper` for `u256`.
    type Uint: UintFuzz;

    const BITS: u32;

    /// Builds the case for `op(a, b)` checked against `expected`; for `Eq`, `1` is `true`.
    fn new(op: BitOp, a: Self::Uint, b: Self::Uint, expected: Self::Uint) -> Self;

    /// `And`, `Or` and the shifts with no `expected`, which the program `unwrap`s.
    fn without_expected(op: BitOp, a: Self::Uint, b: Self::Uint) -> Self;
}

pub fn reference<C: BitCase<Uint = T>, T: UintFuzz>(op: BitOp, operands: Operands<T>) -> C {
    let (a, b) = operands.args();

    C::new(op, a, b, op.apply(operands, C::BITS))
}

/// The reference result with `bit` flipped, which the program must reject.
pub fn wrong_bit<C: BitCase<Uint = T>, T: UintFuzz>(
    op: BitOp,
    operands: Operands<T>,
    bit: u32,
) -> C {
    let (a, b) = operands.args();

    C::new(op, a, b, op.apply(operands, C::BITS) ^ (T::ONE << bit))
}

pub fn missing_expected<C: BitCase<Uint = T>, T: UintFuzz>(op: BitOp, operands: Operands<T>) -> C {
    let (a, b) = operands.args();

    C::without_expected(op, a, b)
}

/// Stamps the `bit` unit and fuzz tests for one width. Each operation gets a module named
/// after its library function.
///
/// In `tests/stdlib/<width>/bit.rs`:
///
/// ```ignore
/// crate::bit_tests!(u2 as u8, exhaustive; and: and_2, or: or_2, eq: eq_2);
/// crate::bit_tests!(u128;
///     and: and_128, or: or_128, eq: eq_128,
///     left_shift: left_shift_128, right_shift: right_shift_128,
/// );
/// crate::bit_tests!(u256 as U256Wrapper;
///     and: and_256, or: or_256,
///     left_shift: left_shift_256, right_shift: right_shift_256,
/// );
/// ```
///
/// The test program must live at `simplicityhl_std::artifacts::tests::<width>::bit`, with the
/// operations in [`BitOp`] order and an `expected: Option<width>` / `expected_bool: bool`
/// witness. A width with no Rust type of its own names the type it is passed as: `u2 as u8`.
///
/// A width past 255 bits (u256) leaves out `eq`: its program has no `eq` and no
/// `expected_bool`, dispatches `and`, `or`, `left_shift`, `right_shift` as `0..=3`, and a `u8`
/// shift amount never reaches its width, so it has no `shift_by_width_or_more`.
///
/// `exhaustive` stamps no fuzz tests: the unit tests check every pair of operands, 2^(2 * bits)
/// of them, so only widths up to `uint::check::EXHAUSTIVE_BITS` compile with it. Other widths
/// check samples, see `uint::check::edges`, and get fuzz tests.
///
/// # Extending
///
/// - **A new width:** add its name to `uint::num::bits_of`, create `tests/stdlib/<width>/bit.rs`
///   with its line and declare `mod bit;` in the width's `mod.rs`. Shifts take a `u8` amount,
///   so a width past 255 bits has no shift past its width: it uses the form without `eq`.
/// - **A new operation in the test program** (say `xor`): add a [`BitOp`] variant whose
///   discriminant is its `is_selected(<index>, ..)`, with its reference in `BitOp::apply`
///   and its result width in `BitOp::result_bits`. Then add `xor: $xor:ident` to the pattern
///   below, an `@op` line for it and `xor: xor_<bits>` to every width's invocation.
/// - **A new scenario:** write `fn <name><C: BitCase<Uint = T>, T: UintFuzz>(.., op)` in
///   `uint::bit::{unit, fuzz}` and add it to the `@op` lines it applies to.
#[macro_export]
macro_rules! bit_tests {
    ($w:ident; $($rest:tt)*) => {
        $crate::bit_tests!(@expand $w as $w, fuzzed; $($rest)*);
    };
    ($w:ident as $t:ident, exhaustive; $($rest:tt)*) => {
        $crate::bit_tests!(@expand $w as $t, exhaustive; $($rest)*);
    };
    ($w:ident as $t:ty; $($rest:tt)*) => {
        $crate::bit_tests!(@expand $w as $t, fuzzed; $($rest)*);
    };
    (
        @expand $w:ident as $t:ty, $mode:ident;
        and: $and:ident, or: $or:ident, eq: $eq:ident
        $(, left_shift: $left_shift:ident, right_shift: $right_shift:ident)? $(,)?
    ) => {
        use simplicityhl_std::artifacts::tests::$w::bit::BitProgram;
        use simplicityhl_std::artifacts::tests::$w::bit::derived_bit::{BitArguments, BitWitness};

        use $crate::uint::bit::case::BitOp;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: BitWitness,
        }

        impl Case {
            fn witness(op: BitOp, a: $t, b: $t, expected: Option<$t>, expected_bool: bool) -> Self {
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

        impl $crate::uint::bit::case::BitCase for Case {
            type Uint = $t;

            const BITS: u32 = $crate::uint::num::bits_of(stringify!($w));

            fn new(op: BitOp, a: $t, b: $t, expected: $t) -> Self {
                match op {
                    BitOp::Eq => Self::witness(op, a, b, None, expected == 1),
                    _ => Self::witness(op, a, b, Some(expected), false),
                }
            }

            fn without_expected(op: BitOp, a: $t, b: $t) -> Self {
                Self::witness(op, a, b, None, false)
            }
        }

        $crate::bit_tests!(@op $mode, $t, $and, And;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::bit_tests!(@op $mode, $t, $or, Or;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::bit_tests!(@op $mode, $t, $eq, Eq;
            unit: [matches_reference, rejects_wrong_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                equal_operands         => equal_operands(),
                one_bit_apart          => one_bit_apart(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $(
            const _: () = assert!(
                <Case as $crate::uint::bit::case::BitCase>::BITS <= u8::MAX as u32,
                "shifts take a u8 amount, so `shift_by_width_or_more` cannot reach this width",
            );

            $crate::bit_tests!(@op $mode, $t, $left_shift, LeftShift;
                unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
                fuzz: [
                    matches_reference      => matches_reference(),
                    within_width           => within_width(),
                    by_zero                => by_zero(),
                    shift_by_width_or_more => shift_by_width_or_more(),
                    rejects_wrong_expected => rejects_wrong_expected(),
                ];
            );
            $crate::bit_tests!(@op $mode, $t, $right_shift, RightShift;
                unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
                fuzz: [
                    matches_reference      => matches_reference(),
                    within_width           => within_width(),
                    by_zero                => by_zero(),
                    shift_by_width_or_more => shift_by_width_or_more(),
                    rejects_wrong_expected => rejects_wrong_expected(),
                ];
            );
        )?
    };
    (
        @expand $w:ident as $t:ty, $mode:ident;
        and: $and:ident, or: $or:ident,
        left_shift: $left_shift:ident, right_shift: $right_shift:ident $(,)?
    ) => {
        use simplicityhl_std::artifacts::tests::$w::bit::BitProgram;
        use simplicityhl_std::artifacts::tests::$w::bit::derived_bit::{BitArguments, BitWitness};

        use $crate::uint::bit::case::BitOp;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: BitWitness,
        }

        impl Case {
            /// The program has no `eq` and no `expected_bool`, so the shifts move down to `2`
            /// and `3`.
            fn witness(op: BitOp, a: $t, b: $t, expected: Option<$t>) -> Self {
                let function_index = match op {
                    BitOp::And => 0,
                    BitOp::Or => 1,
                    BitOp::LeftShift => 2,
                    BitOp::RightShift => 3,
                    BitOp::Eq => panic!("{} has no `eq`", stringify!($w)),
                };

                Case {
                    witness: BitWitness {
                        function_index,
                        first_arg: a.into(),
                        second_arg: b.into(),
                        expected: expected.map(Into::into),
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

        impl $crate::uint::bit::case::BitCase for Case {
            type Uint = $t;

            const BITS: u32 = $crate::uint::num::bits_of(stringify!($w));

            fn new(op: BitOp, a: $t, b: $t, expected: $t) -> Self {
                Self::witness(op, a, b, Some(expected))
            }

            fn without_expected(op: BitOp, a: $t, b: $t) -> Self {
                Self::witness(op, a, b, None)
            }
        }

        const _: () = assert!(
            <Case as $crate::uint::bit::case::BitCase>::BITS > u8::MAX as u32,
            "a width that a u8 shift can pass keeps `eq` and `shift_by_width_or_more`",
        );

        $crate::bit_tests!(@op $mode, $t, $and, And;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::bit_tests!(@op $mode, $t, $or, Or;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::bit_tests!(@op $mode, $t, $left_shift, LeftShift;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                within_width           => within_width(),
                by_zero                => by_zero(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
        $crate::bit_tests!(@op $mode, $t, $right_shift, RightShift;
            unit: [matches_reference, rejects_wrong_expected, rejects_missing_expected];
            fuzz: [
                matches_reference      => matches_reference(),
                within_width           => within_width(),
                by_zero                => by_zero(),
                rejects_wrong_expected => rejects_wrong_expected(),
            ];
        );
    };
    (
        @op $mode:ident, $t:ty, $name:ident, $op:ident;
        unit: [$($unit:ident),* $(,)?];
        fuzz: [$($fuzz:ident => $scenario:ident()),* $(,)?];
    ) => {
        mod $name {
            use super::Case;

            const OP: $crate::uint::bit::case::BitOp = $crate::uint::bit::case::BitOp::$op;

            $crate::bit_tests!(@stamp $mode, $t;
                unit: [$($unit(OP)),*];
                fuzz: [$($fuzz => $scenario(OP)),*];
            );
        }
    };
    (@stamp fuzzed, $t:ty; unit: [$($unit:tt)*]; fuzz: [$($fuzz:tt)*];) => {
        $crate::stamp_uint_tests!($t, bit; unit: [$($unit)*]; fuzz: [$($fuzz)*];);
    };
    (@stamp exhaustive, $t:ty; unit: [$($unit:tt)*]; fuzz: [$($fuzz:tt)*];) => {
        const _: () = assert!(
            <Case as $crate::uint::bit::case::BitCase>::BITS <= $crate::uint::check::EXHAUSTIVE_BITS,
            "the unit tests check only samples of this width, keep its fuzz tests",
        );

        $crate::stamp_uint_tests!($t, bit; unit: [$($unit)*]; fuzz: [];);
    };
}
