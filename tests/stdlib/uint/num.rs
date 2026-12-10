use std::fmt::Debug;
use std::ops::{BitAnd, BitOr, BitXor, RangeInclusive, Shl, Shr};

use primitive_types::{U256, U512};

use simplex::fuzz::proptest::arbitrary::Arbitrary;
use simplex::fuzz::proptest::prelude::{Just, any};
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
///   with no Rust primitive (u256) names the type it is passed as and gives its constants and
///   generators, see its invocation; the type needs the `checked_*` and `wrapping_*` methods
///   and `From` into the wide type.
/// - **A new method on [`UintFuzz`]:** declare it on the trait (with a default body if it can
///   be written from the other methods, like `arb_from`) and implement it in `@impl` below,
///   once for every width.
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
        impl_uint!(@impl $t as $t => $wide;
            $($module)::+::{$program, $derived::{$arguments, $witness}};
            consts: { zero: 0, one: 1, max: $t::MAX, half_max: $t::MAX / 2, mul_bound: 1 << ($t::BITS / 2) };
            arb: { any: arb_any_primitive, range: arb_range_primitive }
            $(; div_by_zero: $div_by_zero)?
        );
    };
    (
        @impl $w:ident as $t:ty => $wide:ty;
        $($module:ident)::+::{$program:ident, $derived:ident::{$arguments:ident, $witness:ident}};
        consts: {
            zero: $zero:expr, one: $one:expr, max: $max:expr,
            half_max: $half_max:expr, mul_bound: $mul_bound:expr $(,)?
        };
        arb: { any: $arb_any:path, range: $arb_range:path $(,)? }
        $(; div_by_zero: $div_by_zero:ident)?
    ) => {
        impl TestUint for $t {
            type Program = simplicityhl_std::artifacts::tests::$w::$($module)::+::$program;
            type Witness = simplicityhl_std::artifacts::tests::$w::$($module)::+::$derived::$witness;

            const ZERO: $t = $zero;
            const ONE: $t = $one;
            const MAX: $t = $max;
            const HALF_MAX: $t = $half_max;
            const MUL_BOUND: $t = $mul_bound;
            const BITS: u32 = bits_of(stringify!($w));

            fn program() -> Self::Program {
                Self::Program::new(&Self::math_arguments())
            }

            #[allow(clippy::useless_conversion)]
            fn witness(op: u8, a: $t, b: $t, expected: Option<$t>) -> Self::Witness {
                Self::Witness {
                    function_index: op,
                    first_arg: a.into(),
                    second_arg: b.into(),
                    expected: expected.map(Into::into),
                }
            }
        }

        impl UintFuzz for $t {
            $(const DIV_BY_ZERO: Expect = Expect::$div_by_zero;)?

            const MATH_PROGRAM: &'static str =
                concat!(stringify!($w), $("::", stringify!($module)),+);

            fn math_arguments() -> simplicityhl_std::artifacts::tests::$w::$($module)::+::$derived::$arguments {
                simplicityhl_std::artifacts::tests::$w::$($module)::+::$derived::$arguments {}
            }

            fn arb_any() -> BoxedStrategy<Self> {
                $arb_any()
            }

            fn arb_range(low: Self, high: Self) -> BoxedStrategy<Self> {
                assert!(low <= high, "empty range {low:?}..={high:?}");

                $arb_range(low, high)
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
                    Arith::Div => a.checked_div(b).unwrap_or(Self::ZERO),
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

fn arb_any_primitive<T: Arbitrary + 'static>() -> BoxedStrategy<T> {
    any::<T>().boxed()
}

fn arb_range_primitive<T: Debug + 'static>(low: T, high: T) -> BoxedStrategy<T>
where
    RangeInclusive<T>: Strategy<Value = T>,
{
    (low..=high).boxed()
}

fn arb_any_u256() -> BoxedStrategy<U256Wrapper> {
    any::<[u8; 32]>()
        .prop_map(|bytes| U256Wrapper(U256::from_big_endian(&bytes)))
        .boxed()
}

/// `value % size` favours the low end of spans that do not divide 2^256, by up to twice as
/// often; the tests need the whole span covered, not uniformity.
fn arb_range_u256(low: U256Wrapper, high: U256Wrapper) -> BoxedStrategy<U256Wrapper> {
    let span = high.0 - low.0;

    arb_any_u256()
        .prop_map(move |value| match span.checked_add(U256::one()) {
            Some(size) => U256Wrapper(low.0 + value.0 % size),
            None => value,
        })
        .boxed()
}

impl_uint!(u8 => u16, u16 => u32, u32 => u64, u64 => u128);

impl_uint!(
    u128 => U256;
    math::api::{ApiProgram, derived_api::{ApiArguments, ApiWitness}};
    div_by_zero: AssertFailed
);

impl_uint!(@impl u256 as U256Wrapper => U512;
    math::api::{ApiProgram, derived_api::{ApiArguments, ApiWitness}};
    consts: {
        zero: U256Wrapper(U256::zero()),
        one: U256Wrapper(U256::one()),
        max: U256Wrapper(U256::MAX),
        half_max: U256Wrapper(U256([u64::MAX, u64::MAX, u64::MAX, u64::MAX >> 1])),
        mul_bound: U256Wrapper(U256([0, 0, 1, 0])),
    };
    arb: { any: arb_any_u256, range: arb_range_u256 };
    div_by_zero: AssertFailed
);
