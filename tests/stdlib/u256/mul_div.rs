crate::mul_div_tests!(u256 as crate::common::u256_wrapper::U256Wrapper);

mod branches {
    use primitive_types::U256;

    use simplex::fuzz::proptest::prelude::Just;
    use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
    use simplex::{FuzzMode, TestContext};

    use crate::common::case::DispatchCase;
    use crate::common::fuzz::accepts;
    use crate::common::u256_wrapper::U256Wrapper;
    use crate::uint::mul_div::case::fitting;
    use crate::uint::num::UintFuzz;

    use super::Case;

    const POW_128: U256 = U256([0, 0, 1, 0]);
    const POW_129: U256 = U256([0, 0, 2, 0]);
    const POW_192: U256 = U256([0, 0, 0, 1]);
    const POW_255: U256 = U256([0, 0, 0, 1 << 63]);

    type Triple = (U256, U256, U256);

    fn case((a, b, c): Triple) -> Case {
        fitting::<Case, U256Wrapper>(U256Wrapper(a), U256Wrapper(b), U256Wrapper(c))
    }

    fn arb(low: U256, high: U256) -> BoxedStrategy<U256> {
        U256Wrapper::arb_range(U256Wrapper(low), U256Wrapper(high))
            .prop_map(|value| value.0)
            .boxed()
    }

    /// The high half of `a * b`: a divisor above it keeps the quotient in 256 bits.
    fn product_high(a: U256, b: U256) -> U256 {
        U256Wrapper(a).mul_wide(U256Wrapper(b)).0.0
    }

    /// `a, b >= 2^128` and `b <= MAX - 2^128`, so the product has a non-zero high half.
    fn arb_wide_operands() -> BoxedStrategy<(U256, U256)> {
        (arb(POW_128, U256::MAX), arb(POW_128, U256::MAX - POW_128)).boxed()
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
                let c = arb(low.max(product_high(a, b) + 1), high);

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

        #[test]
        fn denominator_is_u128() {
            case((U256::MAX, U256::from(u128::MAX - 1), U256::from(u128::MAX))).accepts();
            case((U256::MAX, U256::one(), U256::from(u128::MAX))).accepts();
        }

        #[test]
        fn remainder_is_zero() {
            let a = (POW_128 << 1) + 5;

            case((a, U256::MAX - 7, a)).accepts();
        }

        #[test]
        fn min_denominator_high_half() {
            case((POW_129, POW_129, POW_128 + 1)).accepts();
            case((POW_129, POW_129 - 1, POW_129 - 1)).accepts();
        }

        #[test]
        fn divisor_just_above_product() {
            let (a, b) = (U256::MAX, U256::MAX - POW_128);

            case((a, b, product_high(a, b) + 1)).accepts();
        }

        #[test]
        fn normalized_divisor() {
            case((POW_255, U256::MAX - 1, POW_255 | U256::one())).accepts();
        }

        #[test]
        fn divisor_add_back() {
            case(add_back(U256::MAX, 1)).accepts();
            case(add_back(POW_255, u64::MAX)).accepts();
        }
    }

    mod fuzz {
        use super::*;

        /// `b <= c <= u128::MAX`, so the quotient fits.
        #[simplex::fuzz]
        fn denominator_is_u128(context: TestContext<FuzzMode>) {
            let inputs = (
                arb(U256::one(), U256::MAX),
                arb(U256::one(), U256::from(u128::MAX)),
            )
                .prop_flat_map(|(a, b)| (Just(a), Just(b), arb(b, U256::from(u128::MAX))));

            accepts(&context, inputs, case);
        }

        #[simplex::fuzz]
        fn remainder_is_zero(context: TestContext<FuzzMode>) {
            let inputs = (arb(POW_128, U256::MAX), arb(POW_128, U256::MAX));

            accepts(&context, inputs, |(a, b)| case((a, b, a)));
        }

        /// Every operand in `2^128..2^129`: the divisor has the smallest non-zero high half.
        #[simplex::fuzz]
        fn min_denominator_high_half(context: TestContext<FuzzMode>) {
            let inputs = (
                arb(POW_128, POW_129),
                arb(POW_128, POW_129),
                arb(POW_128, POW_129 - 1),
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
            let operands = (arb(POW_128, U256::MAX), arb(POW_128, POW_192)).boxed();

            accepts(
                &context,
                arb_divisor_above_product(operands, POW_128, POW_255 - 1),
                case,
            );
        }

        #[simplex::fuzz]
        fn divisor_add_back(context: TestContext<FuzzMode>) {
            let inputs = (arb(POW_255, U256::MAX), 1..=u64::MAX);

            accepts(&context, inputs, |(c, q)| case(add_back(c, q)));
        }
    }
}
