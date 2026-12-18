use std::fmt::Debug;

use crate::common::case::DispatchCase;
use crate::common::uint::CommonOp;
use crate::uint::num::UintFuzz;

pub trait MathCase: DispatchCase + Debug {
    type Uint: UintFuzz;

    /// Builds the case for `op(a, b)` checked against `expected`. `gt` / `ge` read
    /// `Some(_)` as `true` and `None` as `false`.
    fn new(op: CommonOp, a: Self::Uint, b: Self::Uint, expected: Option<Self::Uint>) -> Self;
}

/// Stamps the common math unit and fuzz tests for one width.
///
/// In `tests/stdlib/<width>/math.rs`:
///
/// ```ignore
/// crate::uint_math_tests!(u8);
/// ```
///
/// The width must implement [`UintFuzz`] (see `uint::num`), and its test program must live
/// at `simplicityhl_std::artifacts::tests::<width>::math`, or where its `impl_uint!` line in
/// `uint::num` names it. The macro takes only the type, since `impl_uint!` already ties it to
/// its width: `crate::uint_math_tests!(crate::common::u256_wrapper::U256Wrapper)`.
///
/// # Extending
///
/// - **A new width:** implement [`UintFuzz`] for it in `uint::num`, create
///   `tests/stdlib/<width>/math.rs` with the line above and declare `mod math;` in the
///   width's `mod.rs`.
/// - **A unit test:** write a generic `*_boundaries` function in `uint::math::unit` and add its
///   name to `unit` below.
/// - **A fuzz test:** add `<name> => <scenario>(<args>)` to `fuzz` below, with a scenario from
///   `uint::math::fuzz`. Inputs come from `Arith::inputs` and `ordered_inputs` in
///   `uint::math::ops`.
/// - **A new operation in the test program:** add a `CommonOp` variant whose discriminant is
///   its `is_selected(<index>, ..)`. An arithmetic one also needs an `Arith` variant, its
///   reference in `UintFuzz::checked` / `UintFuzz::unguarded` and its inputs in
///   `Arith::inputs`; then add tests as above.
#[macro_export]
macro_rules! uint_math_tests {
    ($t:ty) => {
        #[allow(unused_imports)]
        use std::cmp::Ordering::{Equal, Greater, Less};

        #[allow(unused_imports)]
        use $crate::uint::math::ops::{Cmp::*, Domain::*};
        #[allow(unused_imports)]
        use $crate::uint::num::Arith::*;

        #[derive(Clone, Debug)]
        pub struct Case {
            witness: <$t as $crate::common::uint::TestUint>::Witness,
        }

        impl $crate::common::case::DispatchCase for Case {
            type Program = <$t as $crate::common::uint::TestUint>::Program;

            const PROGRAM_NAME: &'static str = <$t as $crate::uint::num::UintFuzz>::MATH_PROGRAM;

            fn arguments() -> <Self::Program as simplex::program::ProgramSchema>::Arguments {
                <$t as $crate::uint::num::UintFuzz>::math_arguments()
            }

            fn into_witness(self) -> <$t as $crate::common::uint::TestUint>::Witness {
                self.witness
            }

            fn program() -> Self::Program {
                <$t as $crate::common::uint::TestUint>::program()
            }
        }

        impl $crate::uint::math::case::MathCase for Case {
            type Uint = $t;

            fn new(op: $crate::common::uint::CommonOp, a: $t, b: $t, expected: Option<$t>) -> Self {
                Case {
                    witness: <$t as $crate::common::uint::TestUint>::witness(op as u8, a, b, expected),
                }
            }
        }

        $crate::stamp_uint_tests!($t, math;
            unit: [
                checked_add_boundaries, add_boundaries,
                checked_sub_boundaries, sub_boundaries,
                checked_mul_boundaries, mul_boundaries,
                checked_div_boundaries, div_boundaries,
                gt_boundaries, ge_boundaries,
            ];
            fuzz: [
                checked_add_fitting  => checked(Add, Fits),
                checked_add_overflow => checked(Add, Fails),
                safe_add_fitting     => safe_fits(Add),
                safe_add_overflow    => safe_fails(Add),
                checked_sub_fitting  => checked(Sub, Fits),
                checked_sub_overflow => checked(Sub, Fails),
                safe_sub_fitting     => safe_fits(Sub),
                safe_sub_overflow    => safe_fails(Sub),
                checked_mul_fitting  => checked(Mul, Fits),
                checked_mul_overflow => checked(Mul, Fails),
                safe_mul_fitting     => safe_fits(Mul),
                safe_mul_overflow    => safe_fails(Mul),
                checked_div_fitting  => checked(Div, Fits),
                checked_div_by_zero  => checked(Div, Fails),
                safe_div_fitting     => safe_fits(Div),
                safe_div_by_zero     => safe_fails(Div),
                gt_greater           => compare(Gt, Greater),
                gt_equal             => compare(Gt, Equal),
                gt_less              => compare(Gt, Less),
                ge_greater           => compare(Ge, Greater),
                ge_equal             => compare(Ge, Equal),
                ge_less              => compare(Ge, Less),
            ];
        );
    };
}
