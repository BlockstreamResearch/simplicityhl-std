use simplex::elements::{FuzzMode, TestContext};

use crate::common::confidential::{confidential_amount1, explicit_amount1};
use crate::common::fuzz::{accepts, rejects};
use crate::common::fuzz_arb::{
    arb_amount1_confidential, arb_amount1_explicit, arb_confidential_distinct_both,
    arb_confidential_distinct_near_commitment, arb_confidential_distinct_parity_bits,
    arb_confidential1, arb_distinct_near,
};
use crate::common::numerics::u256;
use crate::compare::case;
use crate::uint::num::UintFuzz;

// 0. eq_confidential1
#[simplex::fuzz]
fn eq_confidential1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_confidential1(), |a| {
        case::eq_confidential1(a, a, true)
    });

    rejects(&context, arb_confidential1(), |a| {
        case::eq_confidential1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_confidential1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_confidential1(a, b, false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_confidential1(a, b, false),
    );
    accepts(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_confidential1(a, b, false)
    });

    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_confidential1(a, b, true)
    });
}

// 1. eq_amount1
#[simplex::fuzz]
fn eq_amount1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::eq_amount1(a, a, true)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::eq_amount1(a, a, true)
    });

    rejects(&context, arb_amount1_confidential(), |a| {
        case::eq_amount1(a, a, false)
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::eq_amount1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_amount1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_amount1(confidential_amount1(a), confidential_amount1(b), false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_amount1(confidential_amount1(a), confidential_amount1(b), false),
    );
    accepts(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_amount1(confidential_amount1(a), confidential_amount1(b), false)
    });

    accepts(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::eq_amount1(explicit_amount1(a), explicit_amount1(b), false)
    });

    accepts(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::eq_amount1(
                explicit_amount1(explicit),
                confidential_amount1(conf),
                false,
            )
        },
    );
    accepts(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::eq_amount1(
                confidential_amount1(conf),
                explicit_amount1(explicit),
                false,
            )
        },
    );

    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_amount1(confidential_amount1(a), confidential_amount1(b), true)
    });
    rejects(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::eq_amount1(explicit_amount1(a), explicit_amount1(b), true)
    });
}

// 2. eq_token_amount1
#[simplex::fuzz]
fn eq_token_amount1_equal(context: TestContext<FuzzMode>) {
    accepts(&context, arb_amount1_confidential(), |a| {
        case::eq_token_amount1(a, a, true)
    });

    accepts(&context, arb_amount1_explicit(), |a| {
        case::eq_token_amount1(a, a, true)
    });

    rejects(&context, arb_amount1_confidential(), |a| {
        case::eq_token_amount1(a, a, false)
    });
    rejects(&context, arb_amount1_explicit(), |a| {
        case::eq_token_amount1(a, a, false)
    });
}

#[simplex::fuzz]
fn eq_token_amount1_distinct(context: TestContext<FuzzMode>) {
    accepts(
        &context,
        arb_confidential_distinct_parity_bits(),
        |(a, b)| case::eq_token_amount1(confidential_amount1(a), confidential_amount1(b), false),
    );
    accepts(
        &context,
        arb_confidential_distinct_near_commitment(),
        |(a, b)| case::eq_token_amount1(confidential_amount1(a), confidential_amount1(b), false),
    );
    accepts(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_token_amount1(confidential_amount1(a), confidential_amount1(b), false)
    });

    accepts(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::eq_token_amount1(explicit_amount1(a), explicit_amount1(b), false)
    });

    accepts(&context, u64::arb_any(), |a| {
        case::eq_token_amount1(
            explicit_amount1(a),
            confidential_amount1((0, u256(a.into()))),
            false,
        )
    });
    accepts(
        &context,
        (u64::arb_any(), arb_confidential1()),
        |(explicit, conf)| {
            case::eq_token_amount1(
                confidential_amount1(conf),
                explicit_amount1(explicit),
                false,
            )
        },
    );

    rejects(&context, arb_confidential_distinct_both(), |(a, b)| {
        case::eq_token_amount1(confidential_amount1(a), confidential_amount1(b), true)
    });
    rejects(&context, arb_distinct_near(u64::arb_any()), |(a, b)| {
        case::eq_token_amount1(explicit_amount1(a), explicit_amount1(b), true)
    });
}
