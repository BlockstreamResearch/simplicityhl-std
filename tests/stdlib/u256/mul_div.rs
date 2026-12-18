crate::mul_div_tests!(u256 as crate::common::u256_wrapper::U256Wrapper);

mod branches {
    use primitive_types::U256;

    use simplex::elements::{FuzzMode, TestContext, UnitMode};
    use simplex::fuzz::proptest::prelude::Just;
    use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};

    use crate::common::case::DispatchCase;
    use crate::common::fuzz::accepts;
    use crate::common::u256_wrapper::U256Wrapper;
    use crate::u256::support::{POW_128, POW_129, POW_192, POW_255, arb_range};
    use crate::uint::mul_div::case::fitting;
    use crate::uint::num::UintFuzz;

    use super::Case;

    type Triple = (U256, U256, U256);

    fn case((a, b, c): Triple) -> Case {
        fitting::<Case, U256Wrapper>(U256Wrapper(a), U256Wrapper(b), U256Wrapper(c))
    }

    /// The high half of `a * b`: a divisor above it keeps the quotient in 256 bits.
    fn product_high(a: U256, b: U256) -> U256 {
        U256Wrapper(a).mul_wide(U256Wrapper(b)).0.0
    }

    /// `a, b >= 2^128` and `b <= MAX - 2^128`, so the product has a non-zero high half.
    fn arb_wide_operands() -> BoxedStrategy<(U256, U256)> {
        (
            arb_range(POW_128, U256::MAX),
            arb_range(POW_128, U256::MAX - POW_128),
        )
            .boxed()
    }

    /// A divisor in `max(low, high(a * b) + 1)..=high`.
    fn arb_divisor_above_product(
        operands: BoxedStrategy<(U256, U256)>,
        low: U256,
        high: U256,
    ) -> BoxedStrategy<Triple> {
        operands
            .prop_filter("a divisor fits above the product", move |&(a, b)| {
                low.max(product_high(a, b) + 1) <= high
            })
            .prop_flat_map(move |(a, b)| {
                let c = arb_range(low.max(product_high(a, b) + 1), high);

                (Just(a), Just(b), c)
            })
            .boxed()
    }

    /// `a = (v3, v2, 0, 0)`, `b = q << 192`, `c = (v3, v2, v1, v0)` with `(v1, v0) != 0`: the
    /// quotient word is estimated as `q`, one too large, and added back.
    fn add_back(c: U256, q: u64) -> Triple {
        let c = c | U256::one();

        ((c >> 128) << 128, U256::from(q) << 192, c)
    }

    mod unit {
        use super::*;

        #[simplex::unit]
        fn denominator_is_u128(ctx: TestContext<UnitMode>) {
            case((U256::MAX, U256::from(u128::MAX - 1), U256::from(u128::MAX))).accepts(&ctx);
            case((U256::MAX, U256::one(), U256::from(u128::MAX))).accepts(&ctx);
        }

        #[simplex::unit]
        fn remainder_is_zero(ctx: TestContext<UnitMode>) {
            let a = (POW_128 << 1) + 5;

            case((a, U256::MAX - 7, a)).accepts(&ctx);
        }

        #[simplex::unit]
        fn min_denominator_high_half(ctx: TestContext<UnitMode>) {
            case((POW_129, POW_129, POW_128 + 1)).accepts(&ctx);
            case((POW_129, POW_129 - 1, POW_129 - 1)).accepts(&ctx);
        }

        #[simplex::unit]
        fn divisor_just_above_product(ctx: TestContext<UnitMode>) {
            let (a, b) = (U256::MAX, U256::MAX - POW_128);

            case((a, b, product_high(a, b) + 1)).accepts(&ctx);
        }

        #[simplex::unit]
        fn normalized_divisor(ctx: TestContext<UnitMode>) {
            case((POW_255, U256::MAX - 1, POW_255 | U256::one())).accepts(&ctx);
        }

        #[simplex::unit]
        fn divisor_add_back(ctx: TestContext<UnitMode>) {
            case(add_back(U256::MAX, 1)).accepts(&ctx);
            case(add_back(POW_255, u64::MAX)).accepts(&ctx);
        }
    }

    mod fuzz {
        use super::*;

        /// `b <= c <= u128::MAX`, so the quotient fits.
        #[simplex::fuzz]
        fn denominator_is_u128(context: TestContext<FuzzMode>) {
            let inputs = (
                arb_range(U256::one(), U256::MAX),
                arb_range(U256::one(), U256::from(u128::MAX)),
            )
                .prop_flat_map(|(a, b)| (Just(a), Just(b), arb_range(b, U256::from(u128::MAX))));

            accepts(&context, inputs, case);
        }

        #[simplex::fuzz]
        fn remainder_is_zero(context: TestContext<FuzzMode>) {
            let inputs = (arb_range(POW_128, U256::MAX), arb_range(POW_128, U256::MAX));

            accepts(&context, inputs, |(a, b)| case((a, b, a)));
        }

        /// Every operand in `2^128..2^129`: the divisor has the smallest non-zero high half.
        #[simplex::fuzz]
        fn min_denominator_high_half(context: TestContext<FuzzMode>) {
            let inputs = (
                arb_range(POW_128, POW_129),
                arb_range(POW_128, POW_129),
                arb_range(POW_128, POW_129 - 1),
            );

            accepts(&context, inputs, case);
        }

        /// A wide divisor above the product's high half: Algorithm D on 512 by 256 bits.
        #[simplex::fuzz]
        fn algorithm_d(context: TestContext<FuzzMode>) {
            accepts(
                &context,
                arb_divisor_above_product(arb_wide_operands(), POW_128, U256::MAX),
                case,
            );
        }

        #[simplex::fuzz]
        fn divisor_just_above_product(context: TestContext<FuzzMode>) {
            accepts(&context, arb_wide_operands(), |(a, b)| {
                case((a, b, product_high(a, b) + 1))
            });
        }

        /// `c >= 2^255`: the normalizer is `1`.
        #[simplex::fuzz]
        fn normalized_divisor(context: TestContext<FuzzMode>) {
            accepts(
                &context,
                arb_divisor_above_product(arb_wide_operands(), POW_255, U256::MAX),
                case,
            );
        }

        /// `c < 2^255`: the divisor is scaled up before dividing.
        #[simplex::fuzz]
        fn unnormalized_divisor(context: TestContext<FuzzMode>) {
            let operands = (arb_range(POW_128, U256::MAX), arb_range(POW_128, POW_192)).boxed();

            accepts(
                &context,
                arb_divisor_above_product(operands, POW_128, POW_255 - 1),
                case,
            );
        }

        #[simplex::fuzz]
        fn divisor_add_back(context: TestContext<FuzzMode>) {
            let inputs = (arb_range(POW_255, U256::MAX), 1..=u64::MAX);

            accepts(&context, inputs, |(c, q)| case(add_back(c, q)));
        }
    }
}
