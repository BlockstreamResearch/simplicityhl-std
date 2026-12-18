use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::uint::num::UintFuzz;

/// One conversion of a width's `convert` test program: every conversion returns its input
/// value, so a case is the input and the value `expected` back.
pub trait ConvertCase: DispatchCase + Debug {
    /// The Rust type the source is passed as: `u8` for `u1`, `u2` and `u4`.
    type Uint: UintFuzz;

    const SOURCE_BITS: u32;

    fn new(a: Self::Uint, expected: Self::Uint) -> Self;
}

/// Stamps the `convert` unit and fuzz tests for one width, one module per conversion.
///
/// In `tests/stdlib/<width>/convert.rs`:
///
/// ```ignore
/// crate::convert_tests! {
///     u16;
///     lossless: [u16_to_u32, u16_to_u64, u16_to_u128, u16_to_u256, split_u16_into_u8];
///     narrowing: [safe_u16_to_u1 => u1, safe_u16_to_u8 => u8];
/// }
/// ```
///
/// Conversions are named after the library functions and listed in the order of
/// `is_selected(<index>, ..)` in `<width>/convert.simf`, `lossless` first: the position is the
/// index. A `lossless` conversion accepts every value of the width. A `narrowing` one accepts the
/// values that fit in the type after `=>` and rejects the rest. A width with no Rust type of its
/// own names the type it is passed as: `u2 as u8`. The test program must live at
/// `simplicityhl_std::artifacts::tests::<width>::convert`.
///
/// `u2 as u8, exhaustive` stamps no fuzz tests: on a width this narrow the unit tests already
/// check every value and every result bit.
///
/// # Extending
///
/// - **A new conversion in the test program:** keep the program's order, every lossless
///   conversion before every narrowing one, and insert the function's name at the same
///   position in the table. The position is the index, so a name in the wrong place tests
///   another function, and two lossless conversions swapped still pass: compare the table
///   with the `use` list at the top of `convert.simf`.
/// - **A new width:** add its name to `uint::num::bits_of`, create
///   `tests/stdlib/<width>/convert.rs` with its table and declare `mod convert;` in the width's
///   `mod.rs`. Its Rust type must implement [`UintFuzz`](crate::uint::num::UintFuzz). Mark it
///   `exhaustive` only if it is at most `uint::check::EXHAUSTIVE_BITS` wide; wider widths fail
///   to compile with it.
/// - **A new kind of conversion** (say, a checked one returning `Option`): add a list to the
///   pattern below and a module template for it next to `lossless` and `narrowing`, with
///   scenarios in `uint::convert::{unit, fuzz}`.
#[macro_export]
macro_rules! convert_tests {
    ($w:ident; $($rest:tt)*) => {
        $crate::convert_tests!(@expand $w as $w, fuzzed; $($rest)*);
    };
    ($w:ident as $t:ty; $($rest:tt)*) => {
        $crate::convert_tests!(@expand $w as $t, fuzzed; $($rest)*);
    };
    ($w:ident as $t:ty, exhaustive; $($rest:tt)*) => {
        $crate::convert_tests!(@expand $w as $t, exhaustive; $($rest)*);
    };
    (
        @expand $w:ident as $t:ty, $mode:ident;
        lossless: [$($lossless:ident),* $(,)?];
        narrowing: [$($narrowing:ident => $target:ident),* $(,)?];
    ) => {
        use simplicityhl_std::artifacts::tests::$w::convert::ConvertProgram;
        use simplicityhl_std::artifacts::tests::$w::convert::derived_convert::{
            ConvertArguments, ConvertWitness,
        };

        /// The conversions in program order, so `Function::<name> as u8` is the index.
        #[allow(non_camel_case_types)]
        enum Function {
            $($lossless,)*
            $($narrowing,)*
        }

        /// The conversion behind `is_selected(INDEX, ..)` in the test program.
        #[derive(Clone, Debug)]
        pub struct Conversion<const INDEX: u8> {
            witness: ConvertWitness,
        }

        impl<const INDEX: u8> $crate::common::case::DispatchCase for Conversion<INDEX> {
            type Program = ConvertProgram;

            const PROGRAM_NAME: &'static str = concat!(stringify!($w), "::convert");

            fn arguments() -> ConvertArguments {
                ConvertArguments {}
            }

            fn into_witness(self) -> ConvertWitness {
                self.witness
            }

            fn program() -> ConvertProgram {
                ConvertProgram::new(Self::arguments())
            }
        }

        impl<const INDEX: u8> $crate::uint::convert::case::ConvertCase for Conversion<INDEX> {
            type Uint = $t;

            const SOURCE_BITS: u32 = $crate::uint::num::bits_of(stringify!($w));

            #[allow(clippy::useless_conversion)]
            fn new(a: $t, expected: $t) -> Self {
                Conversion {
                    witness: ConvertWitness {
                        function_index: INDEX,
                        first_arg: a.into(),
                        expected: primitive_types::U256::from(expected).to_big_endian(),
                    },
                }
            }
        }

        $(
            mod $lossless {
                type Case = super::Conversion<{ super::Function::$lossless as u8 }>;
                const FITS: u32 = $crate::uint::num::bits_of(stringify!($w));

                $crate::convert_tests!(@stamp $mode, $t;
                    unit: [preserves_value(FITS), rejects_wrong_expected(FITS)];
                    fuzz: [
                        preserves_value        => preserves_value(FITS),
                        rejects_wrong_expected => rejects_wrong_expected(FITS),
                    ];
                );
            }
        )*

        $(
            mod $narrowing {
                type Case = super::Conversion<{ super::Function::$narrowing as u8 }>;
                const FITS: u32 = $crate::uint::num::bits_of(stringify!($target));

                $crate::convert_tests!(@stamp $mode, $t;
                    unit: [
                        preserves_value(FITS),
                        rejects_overflow(FITS),
                        rejects_wrong_expected(FITS),
                    ];
                    fuzz: [
                        preserves_value        => preserves_value(FITS),
                        rejects_overflow       => rejects_overflow(FITS),
                        rejects_wrong_expected => rejects_wrong_expected(FITS),
                    ];
                );
            }
        )*
    };
    (@stamp fuzzed, $t:ty; unit: [$($unit:tt)*]; fuzz: [$($fuzz:tt)*];) => {
        $crate::stamp_uint_tests!($t, convert; unit: [$($unit)*]; fuzz: [$($fuzz)*];);
    };
    (@stamp exhaustive, $t:ty; unit: [$($unit:tt)*]; fuzz: [$($fuzz:tt)*];) => {
        const _: () = assert!(
            <Case as $crate::uint::convert::case::ConvertCase>::SOURCE_BITS
                <= $crate::uint::check::EXHAUSTIVE_BITS,
            "the unit tests check only samples of this width, keep its fuzz tests",
        );

        $crate::stamp_uint_tests!($t, convert; unit: [$($unit)*]; fuzz: [];);
    };
}
