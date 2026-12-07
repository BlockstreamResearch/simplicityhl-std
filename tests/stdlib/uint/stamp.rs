/// Stamps a width's `mod unit` (`#[test]`) and `mod fuzz` (`#[simplex::fuzz]`) from the
/// generic scenarios in `uint::<module>::{unit, fuzz}`.
///
/// Invoke it next to the width's `Case`: every test calls its scenario with
/// `::<super::Case, <width>>`, and the generated modules `use super::*`, so names imported
/// there can be used as scenario arguments.
///
/// ```ignore
/// crate::stamp_uint_tests!(u8, mul_div;
///     unit: [product_fits, rounds_down];
///     fuzz: [fitting => fitting(), rejects_result_overflow => rejects_result_overflow()];
/// );
/// ```
///
/// A unit test calls the scenario of the same name, with arguments if they follow the name
/// (`rejects_overflow(8)`). A fuzz test names its scenario and arguments, so several tests can
/// share one scenario.
///
/// # Extending
///
/// - **A new group of tests** (say `uint::shift`): write the scenarios in
///   `uint/shift/{unit,fuzz}.rs` as `fn <name><C, T>(<args>)` and
///   `fn <name><C, T>(context: &TestContext<FuzzMode>, <args>)`, where `C` is the case type
///   and `T` the width's [`UintFuzz`](crate::uint::num::UintFuzz) type. Then write a
///   `shift_tests!` macro that defines `Case` and calls this one with `shift` as `$module`,
///   as `uint_math_tests!` does.
/// - **A group nested in another**: pass its path as `$module`б `bit::wide` instead
///   of `uint::bit::wide`. (`uint` appended automatically)
/// - **A test with no fuzz counterpart, or the other way round:** leave the other list empty;
///   both modules are always generated.
#[macro_export]
macro_rules! stamp_uint_tests {
    (
        $t:ty, $($module:ident)::+;
        unit: [$($unit:ident $(($($unit_arg:expr),* $(,)?))?),* $(,)?];
        fuzz: [$($fuzz:ident => $scenario:ident($($arg:expr),* $(,)?)),* $(,)?];
    ) => {
        mod unit {
            #[allow(unused_imports)]
            use super::*;

            #[allow(unused_imports)]
            use $crate::uint::$($module)::+ as scenarios;

            $(
                #[test]
                fn $unit() {
                    scenarios::unit::$unit::<super::Case, $t>($($($unit_arg),*)?);
                }
            )*
        }

        mod fuzz {
            #[allow(unused_imports)]
            use super::*;

            #[allow(unused_imports)]
            use $crate::uint::$($module)::+ as scenarios;

            $(
                #[simplex::fuzz]
                fn $fuzz(context: simplex::TestContext<simplex::FuzzMode>) {
                    scenarios::fuzz::$scenario::<super::Case, $t>(&context, $($arg),*);
                }
            )*
        }
    };
}
