use simplex::elements::{FuzzMode, TestContext};
use simplex::fuzz::proptest::prelude::any;

use crate::asserts::case;
use crate::common::confidential::{confidential_amount1, explicit_amount1};
use crate::common::fuzz::{accepts, rejects};
use crate::common::numerics::U256;
use crate::common::u256_wrapper::U256Wrapper;
use crate::uint::num::UintFuzz;

use crate::common::fuzz_arb::{
    arb_amount1_confidential, arb_amount1_explicit, arb_bool, arb_confidential_distinct_both,
    arb_confidential_distinct_near_commitment, arb_confidential_distinct_parity_bits,
    arb_confidential1, arb_distinct, arb_distinct_near, arb_u1,
};

// 0. assert_eq_1
#[simplex::fuzz]
fn assert_eq_1_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_u1(), |a| case::assert_eq_1(a, a));
}

#[simplex::fuzz]
fn assert_eq_1_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct(arb_u1()), |(a, b)| {
        case::assert_eq_1(a, b)
    });
}

// 1. assert_eq_8
#[simplex::fuzz]
fn assert_eq_8_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, u8::arb_any(), |a| case::assert_eq_8(a, a));
}

#[simplex::fuzz]
fn assert_eq_8_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct_near(u8::arb_any()), |(a, b)| {
        case::assert_eq_8(a, b)
    });
}

// 2. assert_eq_16
#[simplex::fuzz]
fn assert_eq_16_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, u16::arb_any(), |a| case::assert_eq_16(a, a));
}

#[simplex::fuzz]
fn assert_eq_16_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct_near(u16::arb_any()), |(a, b)| {
        case::assert_eq_16(a, b)
    });
}

// 3. assert_eq_32
#[simplex::fuzz]
fn assert_eq_32_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, u32::arb_any(), |a| case::assert_eq_32(a, a));
}

#[simplex::fuzz]
fn assert_eq_32_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct_near(u32::arb_any()), |(a, b)| {
        case::assert_eq_32(a, b)
    });
}

// 4. assert_eq_64
#[simplex::fuzz]
fn assert_eq_64_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, u64::arb_any(), |a| case::assert_eq_64(a, a));
}

#[simplex::fuzz]
fn assert_eq_64_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::assert_eq_64(a, b)
    });
}

// 5. assert_eq_128
#[simplex::fuzz]
fn assert_eq_128_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, u128::arb_any(), |a| case::assert_eq_128(a, a));
}

#[simplex::fuzz]
fn assert_eq_128_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct_near(u128::arb_any()), |(a, b)| {
        case::assert_eq_128(a, b)
    });
}

// 6. assert_eq_256
#[simplex::fuzz]
fn assert_eq_256_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, any::<U256>(), |a| case::assert_eq_256(a, a));
}

#[simplex::fuzz]
fn assert_eq_256_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_distinct_near(U256Wrapper::arb_any()),
        |(a, b)| case::assert_eq_256(a.to_be_bytes(), b.to_be_bytes()),
    );
}

// 7. assert_eq_bool
#[simplex::fuzz]
fn assert_eq_bool_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_bool(), |a| case::assert_eq_bool(a, a));
}

#[simplex::fuzz]
fn assert_eq_bool_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(&context, arb_distinct(arb_bool()), |(a, b)| {
        case::assert_eq_bool(a, b)
    });
}

// 8. assert_eq_confidential1
#[simplex::fuzz]
fn assert_eq_confidential1_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_confidential1(), |a| {
        case::assert_eq_confidential1(a, a)
    });
}

#[simplex::fuzz]
fn assert_eq_confidential1_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::assert_eq_confidential1(a, b),
    );
    rejects(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::assert_eq_confidential1(a, b),
    );
    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::assert_eq_confidential1(a, b)
    });
}

// 9. assert_eq_amount1
#[simplex::fuzz]
fn assert_eq_amount1_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::assert_eq_amount1(a, a)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::assert_eq_amount1(a, a)
    });
}

#[simplex::fuzz]
fn assert_eq_amount1_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::assert_eq_amount1(confidential_amount1(a), confidential_amount1(b)),
    );
    rejects(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::assert_eq_amount1(confidential_amount1(a), confidential_amount1(b)),
    );
    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::assert_eq_amount1(confidential_amount1(a), confidential_amount1(b))
    });

    rejects(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::assert_eq_amount1(explicit_amount1(a), explicit_amount1(b))
    });

    rejects(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::assert_eq_amount1(explicit_amount1(explicit), confidential_amount1(conf))
        },
    );
    rejects(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::assert_eq_amount1(confidential_amount1(conf), explicit_amount1(explicit))
        },
    );
}

// 10. assert_eq_token_amount1
#[simplex::fuzz]
fn assert_eq_token_amount1_accepts_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::assert_eq_token_amount1(a, a)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::assert_eq_token_amount1(a, a)
    });
}

#[simplex::fuzz]
fn assert_eq_token_amount1_rejects_distinct(context: TestContext<FuzzMode>) {
    rejects(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::assert_eq_token_amount1(confidential_amount1(a), confidential_amount1(b)),
    );
    rejects(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::assert_eq_token_amount1(confidential_amount1(a), confidential_amount1(b)),
    );
    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::assert_eq_token_amount1(confidential_amount1(a), confidential_amount1(b))
    });

    rejects(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::assert_eq_token_amount1(explicit_amount1(a), explicit_amount1(b))
    });

    rejects(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::assert_eq_token_amount1(explicit_amount1(explicit), confidential_amount1(conf))
        },
    );
    rejects(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::assert_eq_token_amount1(confidential_amount1(conf), explicit_amount1(explicit))
        },
    );
}

// 11. assert_none_1
#[simplex::fuzz]
fn assert_none_1_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, arb_u1(), |a| case::assert_none_1(Some(a)));
}

// 12. assert_none_8
#[simplex::fuzz]
fn assert_none_8_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, u8::arb_any(), |a| case::assert_none_8(Some(a)));
}

// 13. assert_none_16
#[simplex::fuzz]
fn assert_none_16_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, u16::arb_any(), |a| case::assert_none_16(Some(a)));
}

// 14. assert_none_32
#[simplex::fuzz]
fn assert_none_32_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, u32::arb_any(), |a| case::assert_none_32(Some(a)));
}

// 15. assert_none_64
#[simplex::fuzz]
fn assert_none_64_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, u64::arb_any(), |a| case::assert_none_64(Some(a)));
}

// 16. assert_none_128
#[simplex::fuzz]
fn assert_none_128_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, u128::arb_any(), |a| {
        case::assert_none_128(Some(a))
    });
}

// 17. assert_none_256
#[simplex::fuzz]
fn assert_none_256_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, any::<U256>(), |a| case::assert_none_256(Some(a)));
}

// 18. assert_none_bool
#[simplex::fuzz]
fn assert_none_bool_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, arb_u1(), |a| case::assert_none_bool(Some(a)));
}

// 19. assert_none_confidential1
#[simplex::fuzz]
fn assert_none_confidential1_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, arb_confidential1(), |a| {
        case::assert_none_confidential1(Some(a))
    });
}

// 20. assert_none_amount1
#[simplex::fuzz]
fn assert_none_amount1_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, arb_amount1_confidential(), |a| {
        case::assert_none_amount1(Some(a))
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::assert_none_amount1(Some(a))
    });
}

// 21. assert_none_token_amount1
#[simplex::fuzz]
fn assert_none_token_amount1_rejects_some(context: TestContext<FuzzMode>) {
    rejects(&context, arb_amount1_confidential(), |a| {
        case::assert_none_token_amount1(Some(a))
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::assert_none_token_amount1(Some(a))
    });
}
