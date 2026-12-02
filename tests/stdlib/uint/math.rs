#![allow(dead_code)]

use std::fmt::Debug;

use simplex::fuzz::Expect;
use simplex::fuzz::proptest::prelude::Just;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::{FuzzMode, TestContext};

use crate::common::case::MathCase;
use crate::common::fuzz::{FuzzConfig, check, rejects};
use crate::common::uint::{CommonOp, TestUint};

/// Fuzz-specific number generators for a common unsigned integer width.
pub trait TestUintFuzz: TestUint + Debug + 'static {
    /// Generates any representable value of this uint type.
    fn arb_any() -> BoxedStrategy<Self>;

    /// Generates any representable value except zero.
    fn arb_non_zero() -> BoxedStrategy<Self>;

    /// Generates a value in the inclusive interval `low..=high`.
    fn arb_fitting(low: Self, high: Self) -> BoxedStrategy<Self>;

    fn wrapped_add(self, rhs: Self) -> Self;

    fn wrapped_sub(self, rhs: Self) -> Self;

    fn wrapped_mul(self, rhs: Self) -> Self;

    /// Generates a value in `low..=MAX`, half of the time exactly `low`, so the
    /// boundary that a uniform draw almost never hits on wide types gets exercised.
    fn arb_from(low: Self) -> BoxedStrategy<Self> {
        Just(low)
            .boxed()
            .prop_union(Self::arb_fitting(low, Self::MAX))
            .boxed()
    }

    /// Generates an addend in the fitting range used by `uint.rs`.
    fn arb_fitting_addend() -> BoxedStrategy<Self> {
        Self::arb_fitting(Self::ZERO, Self::HALF_MAX)
    }

    /// Generates a multiplier in the fitting range used by `uint.rs`.
    fn arb_fitting_multiplier() -> BoxedStrategy<Self> {
        Self::arb_fitting(Self::ZERO, Self::MUL_BOUND - Self::ONE)
    }
}

fn uint_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>(
    operation: CommonOp,
    inputs: BoxedStrategy<(T, T, Option<T>)>,
) -> BoxedStrategy<C> {
    let function_index = operation as u8;

    inputs
        .prop_map(move |(a, b, expected)| C::new(function_index, a, b, expected))
        .boxed()
}

/// `a + b > MAX`, with `b` biased towards the smallest overflowing addend.
fn add_overflow_inputs<T: TestUintFuzz>() -> BoxedStrategy<(T, T)> {
    T::arb_fitting(T::ONE, T::MAX)
        .prop_flat_map(|a| (Just(a), T::arb_from(T::MAX - a + T::ONE)))
        .boxed()
}

/// `a < b`, with `b` biased towards `a + 1`.
fn sub_overflow_inputs<T: TestUintFuzz>() -> BoxedStrategy<(T, T)> {
    T::arb_fitting(T::ZERO, T::MAX - T::ONE)
        .prop_flat_map(|a| (Just(a), T::arb_from(a + T::ONE)))
        .boxed()
}

/// `a * b <= MAX`: both factors below `MUL_BOUND`, or any `a` with `b` up to `MAX / a`.
fn mul_fitting_inputs<T: TestUintFuzz>() -> BoxedStrategy<(T, T)> {
    let below_bound = (T::arb_fitting_multiplier(), T::arb_fitting_multiplier()).boxed();
    let up_to_max = T::arb_non_zero()
        .prop_flat_map(|a| (Just(a), T::arb_fitting(T::ZERO, T::MAX / a)))
        .boxed();

    below_bound.prop_union(up_to_max).boxed()
}

/// `a * b > MAX`, with `b` biased towards the smallest overflowing factor `MAX / a + 1`.
fn mul_overflow_inputs<T: TestUintFuzz>() -> BoxedStrategy<(T, T)> {
    T::arb_fitting(T::ONE + T::ONE, T::MAX)
        .prop_flat_map(|a| (Just(a), T::arb_from(T::MAX / a + T::ONE)))
        .boxed()
}

pub fn checked_add_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedAdd,
        (T::arb_fitting_addend(), T::arb_fitting_addend())
            .prop_map(|(a, b)| (a, b, Some(a + b)))
            .boxed(),
    )
}

pub fn checked_add_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedAdd,
        add_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, None))
            .boxed(),
    )
}

pub fn safe_add_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Add,
        (T::arb_fitting_addend(), T::arb_fitting_addend())
            .prop_map(|(a, b)| (a, b, Some(a + b)))
            .boxed(),
    )
}

pub fn safe_add_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Add,
        add_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, Some(a.wrapped_add(b))))
            .boxed(),
    )
}

pub fn checked_sub_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedSub,
        T::arb_fitting(T::ZERO, T::MAX)
            .prop_flat_map(|a| T::arb_fitting(T::ZERO, a).prop_map(move |b| (a, b, Some(a - b))))
            .boxed(),
    )
}

pub fn checked_sub_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedSub,
        sub_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, None))
            .boxed(),
    )
}

pub fn safe_sub_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Sub,
        T::arb_fitting(T::ZERO, T::MAX)
            .prop_flat_map(|a| T::arb_fitting(T::ZERO, a).prop_map(move |b| (a, b, Some(a - b))))
            .boxed(),
    )
}

pub fn safe_sub_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Sub,
        sub_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, Some(a.wrapped_sub(b))))
            .boxed(),
    )
}

pub fn checked_mul_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedMul,
        mul_fitting_inputs::<T>()
            .prop_map(|(a, b)| (a, b, Some(a * b)))
            .boxed(),
    )
}

pub fn checked_mul_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedMul,
        mul_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, None))
            .boxed(),
    )
}

pub fn safe_mul_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Mul,
        mul_fitting_inputs::<T>()
            .prop_map(|(a, b)| (a, b, Some(a * b)))
            .boxed(),
    )
}

pub fn safe_mul_overflow_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Mul,
        mul_overflow_inputs::<T>()
            .prop_map(|(a, b)| (a, b, Some(a.wrapped_mul(b))))
            .boxed(),
    )
}

pub fn checked_div_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedDiv,
        (T::arb_any(), T::arb_non_zero())
            .prop_map(|(a, b)| (a, b, Some(a / b)))
            .boxed(),
    )
}

pub fn checked_div_by_zero_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::CheckedDiv,
        T::arb_any().prop_map(|a| (a, T::ZERO, None)).boxed(),
    )
}

pub fn safe_div_fitting_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Div,
        (T::arb_any(), T::arb_non_zero())
            .prop_map(|(a, b)| (a, b, Some(a / b)))
            .boxed(),
    )
}

/// `Some(ZERO)` is what `jet::divide_N(a, 0)` returns, so as in `safe_add_overflow_strategy`
/// only the zero-divisor guard can reject.
pub fn safe_div_by_zero_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Div,
        T::arb_any()
            .prop_map(|a| (a, T::ZERO, Some(T::ZERO)))
            .boxed(),
    )
}

pub fn gt_greater_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Gt,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|b| {
                T::arb_fitting(b + T::ONE, T::MAX).prop_map(move |a| (a, b, Some(T::ZERO)))
            })
            .boxed(),
    )
}

pub fn gt_equal_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Gt,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_map(|a| (a, a, None))
            .boxed(),
    )
}

pub fn gt_less_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Gt,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|a| T::arb_fitting(a + T::ONE, T::MAX).prop_map(move |b| (a, b, None)))
            .boxed(),
    )
}

pub fn ge_greater_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Ge,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|b| {
                T::arb_fitting(b + T::ONE, T::MAX).prop_map(move |a| (a, b, Some(T::ZERO)))
            })
            .boxed(),
    )
}

pub fn ge_equal_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Ge,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_map(|a| (a, a, Some(T::ZERO)))
            .boxed(),
    )
}

pub fn ge_less_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>() -> BoxedStrategy<C> {
    uint_strategy(
        CommonOp::Ge,
        T::arb_fitting(T::ZERO, T::MAX - T::ONE)
            .prop_flat_map(|a| T::arb_fitting(a + T::ONE, T::MAX).prop_map(move |b| (a, b, None)))
            .boxed(),
    )
}

pub fn run_uint_fuzz<C: MathCase>(
    context: TestContext<FuzzMode>,
    strategy: BoxedStrategy<C>,
    expect: Expect,
) -> anyhow::Result<()> {
    match expect {
        // Every scenario here sets the expected output itself, so the spec only restates it.
        Expect::Accept | Expect::Any => check(
            &context,
            FuzzConfig::default(),
            strategy,
            |case| case,
            move |_| expect,
        ),
        // A run where every case rejects needs `allow_unspendable`, which only `rejects` sets.
        Expect::Reject => rejects(&context, strategy, |case| case),
    }

    Ok(())
}

/// Stamps the common `#[simplex::fuzz]` fuzz tests for one unsigned width.
///
/// Each expansion still emits one independently selectable fuzz test per
/// scenario. The macro only removes the identical runner wiring from the
/// width-specific test modules.
///
/// # Usage
///
/// ```ignore
/// uint_fuzz_tests!(Case);
/// ```
///
/// The argument is the width's [`MathCase`]; its `Uint` must implement
/// [`TestUintFuzz`], including its bounded number-generation strategy.
///
/// # How to expand it
///
/// **Add a new scenario** (e.g. `checked_add_max_plus_one`):
/// 1. Choose a descriptive, unique test name.
/// 2. Add a generic strategy function to this module with the signature
///    `pub fn checked_add_max_plus_one_strategy<C: MathCase<Uint = T>, T: TestUintFuzz>()
///    -> BoxedStrategy<C>`.
/// 3. Choose the expected execution outcome from `simplex::fuzz::Expect`.
/// 4. Add an entry to the `@stub` invocation below in the form
///    `<test_name> <strategy_name> <expected_outcome>;`.
///    This generates the test for every type passed to `uint_fuzz_tests!`.
///
/// **Remove a scenario:** delete its generic function and its name from the list.
///
/// The name in the `@stub` list must match the generic function name exactly;
/// the stub calls `crate::uint::math::<name>::<$c, <$c as MathCase>::Uint>`.
///
/// Each strategy name must match a generic function in `uint::math`.
/// The public rule delegates to the internal `@stub` rule, which generates one
/// `#[simplex::fuzz]` test per entry and passes its strategy and expected outcome
/// to `run_uint_fuzz`.
#[macro_export]
macro_rules! uint_fuzz_tests {
    ($c:ty) => {
        $crate::uint_fuzz_tests!(@stub $c;
            checked_add_fitting checked_add_fitting_strategy simplex::fuzz::Expect::Accept;
            checked_add_overflow checked_add_overflow_strategy simplex::fuzz::Expect::Accept;
            safe_add_fitting safe_add_fitting_strategy simplex::fuzz::Expect::Accept;
            safe_add_overflow safe_add_overflow_strategy simplex::fuzz::Expect::Reject;
            checked_sub_fitting checked_sub_fitting_strategy simplex::fuzz::Expect::Accept;
            checked_sub_overflow checked_sub_overflow_strategy simplex::fuzz::Expect::Accept;
            safe_sub_fitting safe_sub_fitting_strategy simplex::fuzz::Expect::Accept;
            safe_sub_overflow safe_sub_overflow_strategy simplex::fuzz::Expect::Reject;
            checked_mul_fitting checked_mul_fitting_strategy simplex::fuzz::Expect::Accept;
            checked_mul_overflow checked_mul_overflow_strategy simplex::fuzz::Expect::Accept;
            safe_mul_fitting safe_mul_fitting_strategy simplex::fuzz::Expect::Accept;
            safe_mul_overflow safe_mul_overflow_strategy simplex::fuzz::Expect::Reject;
            checked_div_fitting checked_div_fitting_strategy simplex::fuzz::Expect::Accept;
            checked_div_by_zero checked_div_by_zero_strategy simplex::fuzz::Expect::Accept;
            safe_div_fitting safe_div_fitting_strategy simplex::fuzz::Expect::Accept;
            safe_div_by_zero safe_div_by_zero_strategy simplex::fuzz::Expect::Reject;
            gt_greater gt_greater_strategy simplex::fuzz::Expect::Accept;
            gt_equal gt_equal_strategy simplex::fuzz::Expect::Accept;
            gt_less gt_less_strategy simplex::fuzz::Expect::Accept;
            ge_greater ge_greater_strategy simplex::fuzz::Expect::Accept;
            ge_equal ge_equal_strategy simplex::fuzz::Expect::Accept;
            ge_less ge_less_strategy simplex::fuzz::Expect::Accept;
        );
    };
    (@stub $c:ty; $(
        $name:ident $strategy:ident $expected_execution:expr;
    )+) => {
        $(
            #[simplex::fuzz]
            fn $name(context: simplex::TestContext<simplex::FuzzMode>) -> anyhow::Result<()> {
                $crate::uint::math::run_uint_fuzz::<$c>(
                    context,
                    $crate::uint::math::$strategy::<
                        $c,
                        <$c as $crate::common::case::MathCase>::Uint,
                    >(),
                    $expected_execution,
                )
            }
        )+
    };
}

/// Stamps node-free `#[test]` edge cases for the common operations of one width.
///
/// Each case runs the program locally through `common::unit` via
/// (`DispatchCase::accepts` / `DispatchCase::rejects`).
///
/// # Usage
///
/// ```ignore
/// mod unit {
///     uint_unit_tests!(Case);
/// }
/// ```
///
/// The argument is the width's [`MathCase`](crate::common::case::MathCase). Invoke the macro inside its own
/// module: it brings `use` items, `type T` and a `case` helper into scope.
///
/// # How to expand it
///
/// **Add a case** to an existing operation: add a line to its `*_boundaries` test,
/// `case(<op>, a, b, expected).accepts()` or `.rejects(<reason>)`.
/// - `<op>` is a `CommonOp` variant (`CheckedAdd`, `Add`, ..., `Ge`).
/// - `expected` is `Option<T>`; `gt` / `ge` read `Some(_)` as `true` and `None` as `false`.
/// - `<reason>` is `AssertFailed` for a wrong value, or `PrunedBranch` for `unwrap(None)`
///   (a safe op that overflows, or a `Some` expected from a checked op that returns `None`).
///
/// **Add an operation:** add its `CommonOp` variant, then a `// N. <op>` section with a
/// `#[test] fn <op>_boundaries()`. `N` must match `is_selected(N, ..)` in `math.simf`.
///
/// Use generic bounds (`T::ZERO`, `T::ONE`, `T::MAX`, `T::HALF_MAX`, `T::MUL_BOUND`)
/// so that every width that invokes the macro gets the case.
#[macro_export]
macro_rules! uint_unit_tests {
    ($c:ty) => {
        use $crate::common::case::{DispatchCase, MathCase};
        use $crate::common::core::Expect::{AssertFailed, PrunedBranch};
        use $crate::common::uint::CommonOp::*;
        use $crate::common::uint::TestUint;

        type T = <$c as MathCase>::Uint;

        fn case(op: $crate::common::uint::CommonOp, a: T, b: T, expected: Option<T>) -> $c {
            <$c>::new(op as u8, a, b, expected)
        }

        // 0. checked_add
        #[test]
        fn checked_add_boundaries() {
            case(CheckedAdd, T::HALF_MAX, T::HALF_MAX, Some(T::MAX - T::ONE)).accepts();
            case(CheckedAdd, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(CheckedAdd, T::MAX, T::ONE, None).accepts();
            case(CheckedAdd, T::MAX, T::MAX, None).accepts();
            case(CheckedAdd, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
            case(CheckedAdd, T::ONE, T::ONE, None).rejects(AssertFailed);
            case(CheckedAdd, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
        }

        // 1. add
        #[test]
        fn add_boundaries() {
            case(Add, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(Add, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
            case(Add, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
        }

        // 2. checked_sub
        #[test]
        fn checked_sub_boundaries() {
            case(CheckedSub, T::MAX, T::MAX, Some(T::ZERO)).accepts();
            case(CheckedSub, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(CheckedSub, T::ZERO, T::ONE, None).accepts();
            case(CheckedSub, T::ZERO, T::MAX, None).accepts();
            case(CheckedSub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
            case(CheckedSub, T::ONE, T::ZERO, None).rejects(AssertFailed);
        }

        // 3. sub
        #[test]
        fn sub_boundaries() {
            case(Sub, T::ONE, T::ONE, Some(T::ZERO)).accepts();
            case(Sub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
            case(Sub, T::MAX, T::ONE, Some(T::MAX)).rejects(AssertFailed);
        }

        // 4. checked_mul
        #[test]
        fn checked_mul_boundaries() {
            let below = T::MUL_BOUND - T::ONE;

            case(CheckedMul, below, below, Some(below * below)).accepts();
            case(CheckedMul, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(CheckedMul, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
            case(CheckedMul, T::MUL_BOUND, T::MUL_BOUND, None).accepts();
            case(CheckedMul, T::MAX, T::ONE + T::ONE, None).accepts();
            case(CheckedMul, T::MAX, T::ONE + T::ONE, Some(T::MAX - T::ONE)).rejects(PrunedBranch);
            case(CheckedMul, T::ONE, T::ONE, Some(T::ZERO)).rejects(AssertFailed);
        }

        // 5. mul
        #[test]
        fn mul_boundaries() {
            case(Mul, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(Mul, T::MUL_BOUND, T::MUL_BOUND, Some(T::ZERO)).rejects(PrunedBranch);
        }

        // 6. checked_div
        #[test]
        fn checked_div_boundaries() {
            case(CheckedDiv, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(CheckedDiv, T::MAX, T::MAX, Some(T::ONE)).accepts();
            case(CheckedDiv, T::ONE, T::MAX, Some(T::ZERO)).accepts();
            case(CheckedDiv, T::MAX, T::ZERO, None).accepts();
            case(CheckedDiv, T::ZERO, T::ZERO, None).accepts();
            case(CheckedDiv, T::MAX, T::ZERO, Some(T::ZERO)).rejects(PrunedBranch);
            case(CheckedDiv, T::MAX, T::ONE, None).rejects(AssertFailed);
        }

        // 7. div
        #[test]
        fn div_boundaries() {
            case(Div, T::MAX, T::MAX, Some(T::ONE)).accepts();
            case(Div, T::MAX, T::ZERO, Some(T::ZERO)).rejects(PrunedBranch);
        }

        // 8. gt
        #[test]
        fn gt_boundaries() {
            case(Gt, T::MAX, T::MAX - T::ONE, Some(T::ZERO)).accepts();
            case(Gt, T::ONE, T::ZERO, Some(T::ZERO)).accepts();
            case(Gt, T::MAX, T::MAX, None).accepts();
            case(Gt, T::ZERO, T::ZERO, None).accepts();
            case(Gt, T::ZERO, T::MAX, None).accepts();
            case(Gt, T::MAX, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
        }

        // 9. ge
        #[test]
        fn ge_boundaries() {
            case(Ge, T::MAX, T::MAX, Some(T::ZERO)).accepts();
            case(Ge, T::ZERO, T::ZERO, Some(T::ZERO)).accepts();
            case(Ge, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
            case(Ge, T::MAX - T::ONE, T::MAX, None).accepts();
            case(Ge, T::MAX - T::ONE, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
        }
    };
}
