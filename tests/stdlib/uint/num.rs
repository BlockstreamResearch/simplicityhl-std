use std::fmt::Debug;
use std::ops::{BitAnd, BitOr, BitXor, Shl, Shr};

use primitive_types::{U256, U512};

use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::program::ProgramSchema;

use crate::common::core::Expect;
use crate::common::u256_wrapper::U256Wrapper;
use crate::common::uint::TestUint;

/// An arithmetic operation with a checked (`Option`) and a safe (`unwrap`ping) variant.
#[derive(Clone, Copy, Debug)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
}

/// A width that the `uint` tests run for: value generators plus the reference arithmetic
/// the expectations are computed from.
pub trait UintFuzz:
    TestUint<Program: ProgramSchema>
    + From<u8>
    + BitAnd<Output = Self>
    + BitOr<Output = Self>
    + BitXor<Output = Self>
    + Shl<u32, Output = Self>
    + Shr<u32, Output = Self>
    + Debug
    + 'static
{
    /// How the safe `div` rejects a zero divisor: up to u64 it `unwrap`s `checked_div`, u128
    /// and u256 assert the divisor in `div_mod_128` and `div_mod_256`.
    const DIV_BY_ZERO: Expect = Expect::PrunedBranch;

    /// The name of the `math` test program, [`TestUint::Program`], in messages.
    const MATH_PROGRAM: &'static str;

    fn math_arguments() -> <Self::Program as ProgramSchema>::Arguments;

    fn arb_any() -> BoxedStrategy<Self>;

    /// Generates a value in `low..=high`.
    fn arb_range(low: Self, high: Self) -> BoxedStrategy<Self>;

    /// `op(a, b)`, or `None` if it overflows or divides by zero.
    fn checked(op: Arith, a: Self, b: Self) -> Option<Self>;

    /// What the safe variant of `op` returns without its guard: the wrapped result, or `0`
    /// for a zero divisor, which is what `jet::divide_N` returns.
    fn unguarded(op: Arith, a: Self, b: Self) -> Self;

    /// `self * rhs` as `(high, low)` halves.
    fn mul_wide(self, rhs: Self) -> (Self, Self);

    /// `self * rhs / divisor` as `(high, low)` halves.
    fn mul_div_wide(self, rhs: Self, divisor: Self) -> (Self, Self);

    /// The largest value that fits in `bits` bits.
    fn max_of(bits: u32) -> Self {
        Self::MAX >> (Self::BITS - bits)
    }

    fn arb_non_zero() -> BoxedStrategy<Self> {
        Self::arb_range(Self::ONE, Self::MAX)
    }

    /// Generates a value in `low..=MAX`, half of the time exactly `low`, so the
    /// boundary that a uniform draw almost never hits on wide types gets exercised.
    fn arb_from(low: Self) -> BoxedStrategy<Self> {
        Just(low)
            .boxed()
            .prop_union(Self::arb_range(low, Self::MAX))
            .boxed()
    }
}

/// The bit width of the SimplicityHL type `name`, including the ones Rust lacks. Used in
/// constants, so an unknown name fails to compile. A new width needs an arm here.
pub const fn bits_of(name: &str) -> u32 {
    match name.as_bytes() {
        b"u1" => 1,
        b"u2" => 2,
        b"u4" => 4,
        b"u8" => 8,
        b"u16" => 16,
        b"u32" => 32,
        b"u64" => 64,
        b"u128" => 128,
        b"u256" => 256,
        _ => panic!("not a SimplicityHL unsigned type"),
    }
}

/// A value twice as wide as `T`, split into `T` halves.
pub trait Halves<T> {
    /// `(high, low)`.
    fn halves(self) -> (T, T);
}

macro_rules! impl_halves {
    ($($wide:ty => $t:ident),+ $(,)?) => {
        $(
            impl Halves<$t> for $wide {
                fn halves(self) -> ($t, $t) {
                    ((self >> $t::BITS) as $t, self as $t)
                }
            }
        )+
    };
}

impl_halves!(u16 => u8, u32 => u16, u64 => u32, u128 => u64);

impl Halves<u128> for U256 {
    fn halves(self) -> (u128, u128) {
        ((self >> 128).low_u128(), self.low_u128())
    }
}

impl Halves<U256Wrapper> for U512 {
    fn halves(self) -> (U256Wrapper, U256Wrapper) {
        let bytes = self.to_big_endian();

        (
            U256Wrapper(U256::from_big_endian(&bytes[..32])),
            U256Wrapper(U256::from_big_endian(&bytes[32..])),
        )
    }
}

/// Implements [`UintFuzz`] and its supertrait [`TestUint`] for each width, both
/// with the width's `math` test program.
/// - `UintFuzz` drives the shared `uint` tests.
/// - `asserts` uses `TestUint` on its own.
///
/// # Extending
///
/// - **A new width:** add `<width> => <twice as wide>` to the first invocation below, with
///   [`Halves`] implemented for the wide type, which holds the full product for `mul_wide` and
///   `mul_div_wide`. The width also needs a `math` test program at
///   `simplicityhl_std::artifacts::tests::<width>::math`; a program elsewhere is named after
///   `;`, as u128 does, followed by its [`UintFuzz::DIV_BY_ZERO`] if not the default. A width
///   with no Rust primitive (u256) is implemented by hand below.
/// - **A new method on [`UintFuzz`]:** declare it on the trait (with a default body if it can
///   be written from the other methods, like `arb_from`) and implement it here once for every
///   width.
macro_rules! impl_uint {
    ($($t:ident => $wide:ty),+ $(,)?) => {
        $(
            impl_uint!($t => $wide; math::{MathProgram, derived_math::{MathArguments, MathWitness}});
        )+
    };
    (
        $t:ident => $wide:ty;
        $($module:ident)::+::{$program:ident, $derived:ident::{$arguments:ident, $witness:ident}}
        $(; div_by_zero: $div_by_zero:ident)?
    ) => {
        impl TestUint for $t {
            type Program = simplicityhl_std::artifacts::tests::$t::$($module)::+::$program;
            type Witness = simplicityhl_std::artifacts::tests::$t::$($module)::+::$derived::$witness;

            const ZERO: $t = 0;
            const ONE: $t = 1;
            const MAX: $t = $t::MAX;
            const HALF_MAX: $t = $t::MAX / 2;
            const MUL_BOUND: $t = 1 << ($t::BITS / 2);
            const BITS: u32 = $t::BITS;

            fn program() -> Self::Program {
                Self::Program::new(&Self::math_arguments())
            }

            fn witness(op: u8, a: $t, b: $t, expected: Option<$t>) -> Self::Witness {
                Self::Witness {
                    function_index: op,
                    first_arg: a,
                    second_arg: b,
                    expected,
                }
            }
        }

        impl UintFuzz for $t {
            $(const DIV_BY_ZERO: Expect = Expect::$div_by_zero;)?

            const MATH_PROGRAM: &'static str =
                concat!(stringify!($t), $("::", stringify!($module)),+);

            fn math_arguments() -> simplicityhl_std::artifacts::tests::$t::$($module)::+::$derived::$arguments {
                simplicityhl_std::artifacts::tests::$t::$($module)::+::$derived::$arguments {}
            }

            fn arb_any() -> BoxedStrategy<Self> {
                simplex::fuzz::proptest::prelude::any::<$t>().boxed()
            }

            fn arb_range(low: Self, high: Self) -> BoxedStrategy<Self> {
                assert!(low <= high, "empty range {low}..={high}");

                (low..=high).boxed()
            }

            fn checked(op: Arith, a: Self, b: Self) -> Option<Self> {
                match op {
                    Arith::Add => a.checked_add(b),
                    Arith::Sub => a.checked_sub(b),
                    Arith::Mul => a.checked_mul(b),
                    Arith::Div => a.checked_div(b),
                }
            }

            fn unguarded(op: Arith, a: Self, b: Self) -> Self {
                match op {
                    Arith::Add => a.wrapping_add(b),
                    Arith::Sub => a.wrapping_sub(b),
                    Arith::Mul => a.wrapping_mul(b),
                    Arith::Div => a.checked_div(b).unwrap_or(0),
                }
            }

            fn mul_wide(self, rhs: Self) -> (Self, Self) {
                (<$wide>::from(self) * <$wide>::from(rhs)).halves()
            }

            fn mul_div_wide(self, rhs: Self, divisor: Self) -> (Self, Self) {
                (<$wide>::from(self) * <$wide>::from(rhs) / <$wide>::from(divisor)).halves()
            }
        }
    };
}

impl_uint!(u8 => u16, u16 => u32, u32 => u64, u64 => u128);

impl_uint!(
    u128 => U256;
    math::api::{ApiProgram, derived_api::{ApiArguments, ApiWitness}};
    div_by_zero: AssertFailed
);

mod u256_impl {
    use super::*;

    use simplicityhl_std::artifacts::tests::u256::math::api::ApiProgram;
    use simplicityhl_std::artifacts::tests::u256::math::api::derived_api::{
        ApiArguments, ApiWitness,
    };

    impl TestUint for U256Wrapper {
        type Program = ApiProgram;
        type Witness = ApiWitness;

        const ZERO: Self = U256Wrapper(U256::zero());
        const ONE: Self = U256Wrapper(U256::one());
        const MAX: Self = U256Wrapper(U256::MAX);
        /// `2^255 − 1`.
        const HALF_MAX: Self = U256Wrapper(U256([u64::MAX, u64::MAX, u64::MAX, u64::MAX >> 1]));
        /// `2^128`.
        const MUL_BOUND: Self = U256Wrapper(U256([0, 0, 1, 0]));
        const BITS: u32 = 256;

        fn program() -> ApiProgram {
            ApiProgram::new(Self::math_arguments())
        }

        fn witness(op: u8, a: Self, b: Self, expected: Option<Self>) -> ApiWitness {
            ApiWitness {
                function_index: op,
                first_arg: a.into(),
                second_arg: b.into(),
                expected: expected.map(Into::into),
            }
        }
    }

    impl UintFuzz for U256Wrapper {
        const DIV_BY_ZERO: Expect = Expect::AssertFailed;

        const MATH_PROGRAM: &'static str = "u256::math::api";

        fn math_arguments() -> ApiArguments {
            ApiArguments {}
        }

        fn arb_any() -> BoxedStrategy<Self> {
            simplex::fuzz::proptest::prelude::any::<[u8; 32]>()
                .prop_map(|bytes| U256Wrapper(U256::from_big_endian(&bytes)))
                .boxed()
        }

        /// Maps a uniform draw onto the range; the modulo bias is negligible at this width.
        fn arb_range(low: Self, high: Self) -> BoxedStrategy<Self> {
            assert!(low <= high, "empty range {low:?}..={high:?}");

            let span = high.0 - low.0;

            Self::arb_any()
                .prop_map(move |value| match span.checked_add(U256::one()) {
                    Some(size) => U256Wrapper(low.0 + value.0 % size),
                    None => value,
                })
                .boxed()
        }

        fn checked(op: Arith, a: Self, b: Self) -> Option<Self> {
            match op {
                Arith::Add => a.0.checked_add(b.0),
                Arith::Sub => a.0.checked_sub(b.0),
                Arith::Mul => a.0.checked_mul(b.0),
                Arith::Div => a.0.checked_div(b.0),
            }
            .map(U256Wrapper)
        }

        fn unguarded(op: Arith, a: Self, b: Self) -> Self {
            U256Wrapper(match op {
                Arith::Add => a.0.overflowing_add(b.0).0,
                Arith::Sub => a.0.overflowing_sub(b.0).0,
                Arith::Mul => a.0.overflowing_mul(b.0).0,
                Arith::Div => a.0.checked_div(b.0).unwrap_or_default(),
            })
        }

        fn mul_wide(self, rhs: Self) -> (Self, Self) {
            self.0.full_mul(rhs.0).halves()
        }

        fn mul_div_wide(self, rhs: Self, divisor: Self) -> (Self, Self) {
            (self.0.full_mul(rhs.0) / U512::from(divisor.0)).halves()
        }
    }
}
