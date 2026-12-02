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
#[macro_export]
macro_rules! stamp_uint_tests {
    (
        $t:ty, $module:ident;
        unit: [$($unit:ident $(($($unit_arg:expr),* $(,)?))?),* $(,)?];
        fuzz: [$($fuzz:ident => $scenario:ident($($arg:expr),* $(,)?)),* $(,)?];
    ) => {
        mod unit {
            #[allow(unused_imports)]
            use super::*;

            $(
                #[test]
                fn $unit() {
                    $crate::uint::$module::unit::$unit::<super::Case, $t>($($($unit_arg),*)?);
                }
            )*
        }

        mod fuzz {
            #[allow(unused_imports)]
            use super::*;

            $(
                #[simplex::fuzz]
                fn $fuzz(context: simplex::TestContext<simplex::FuzzMode>) {
                    $crate::uint::$module::fuzz::$scenario::<super::Case, $t>(&context, $($arg),*);
                }
            )*
        }
    };
}
