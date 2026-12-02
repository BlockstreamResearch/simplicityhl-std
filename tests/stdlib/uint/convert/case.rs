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

/// The bit width of the SimplicityHL type `name`, including the ones Rust lacks. Used in
/// constants, so an unknown name fails to compile.
pub const fn bits_of(name: &str) -> u32 {
    match name.as_bytes() {
        b"u1" => 1,
        b"u2" => 2,
        b"u4" => 4,
        b"u8" => 8,
        b"u16" => 16,
        b"u32" => 32,
        b"u64" => 64,
        _ => panic!("not a SimplicityHL unsigned type"),
    }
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
#[macro_export]
macro_rules! convert_tests {
    ($w:ident; $($rest:tt)*) => {
        $crate::convert_tests!($w as $w; $($rest)*);
    };
    (
        $w:ident as $t:ident;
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
        }

        impl<const INDEX: u8> $crate::uint::convert::case::ConvertCase for Conversion<INDEX> {
            type Uint = $t;

            const SOURCE_BITS: u32 = $crate::uint::convert::case::bits_of(stringify!($w));

            fn new(a: $t, expected: $t) -> Self {
                Conversion {
                    witness: ConvertWitness {
                        function_index: INDEX,
                        first_arg: a,
                        expected: $crate::common::numerics::u256(u128::from(expected)),
                    },
                }
            }
        }

        $(
            mod $lossless {
                type Case = super::Conversion<{ super::Function::$lossless as u8 }>;
                const FITS: u32 = $crate::uint::convert::case::bits_of(stringify!($w));

                $crate::stamp_uint_tests!($t, convert;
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
                const FITS: u32 = $crate::uint::convert::case::bits_of(stringify!($target));

                $crate::stamp_uint_tests!($t, convert;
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
}
