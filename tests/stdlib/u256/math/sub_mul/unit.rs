use primitive_types::U256;

use crate::common::case::DispatchCase;
use crate::common::core::Expect::PrunedBranch;
use crate::u256::support::{POW_255, bit, halves, join, pairs, values, words};
use crate::uint::check::{accepted, check_all, rejected};

use super::case::{
    self, BORROW, Flagged, NO_BORROW, Wide, Wide640, mul_512_128_reference, mul_wide, sub_reference,
};

/// The result with each part wrong in turn: both ends of the value, and the flag.
fn wrong_flagged((flag, value): Flagged) -> [Flagged; 3] {
    [
        (flag, value ^ U256::one()),
        (flag, value ^ POW_255),
        (!flag, value),
    ]
}

/// The result with both ends of each half wrong in turn. The contract checks only the low
/// `high_bits` of the high half.
fn wrong_wide((high, low): Wide, high_bits: u32) -> [Wide; 4] {
    [
        (high ^ U256::one(), low),
        (high ^ bit(high_bits - 1), low),
        (high, low ^ U256::one()),
        (high, low ^ POW_255),
    ]
}

fn wrong_640((top, middle, low): Wide640) -> [Wide640; 6] {
    [
        (top ^ 1, middle, low),
        (top ^ (1 << 127), middle, low),
        (top, middle ^ U256::one(), low),
        (top, middle ^ POW_255, low),
        (top, middle, low ^ U256::one()),
        (top, middle, low ^ POW_255),
    ]
}

// 0. sub_256_borrow

#[test]
fn sub_256_borrow_matches_reference() {
    accepted(pairs().map(|(a, b)| case::sub_256_borrow_reference(a, b)));
}

#[test]
fn sub_256_borrow_half_boundaries() {
    // Equal low halves: no borrow from the low half into the high one.
    case::sub_256_borrow(join(7, 9), join(3, 9), (NO_BORROW, join(4, 0))).accepts();

    // Low halves that differ by a whole half.
    case::sub_256_borrow(
        join(3, u128::MAX),
        join(7, 0),
        (BORROW, join(u128::MAX - 3, u128::MAX)),
    )
    .accepts();

    case::sub_256_borrow(U256::MAX, U256::zero(), (NO_BORROW, U256::MAX)).accepts();
    case::sub_256_borrow(U256::zero(), U256::MAX, (BORROW, U256::one())).accepts();
}

#[test]
fn sub_256_borrow_rejects_wrong_result() {
    rejected(pairs().flat_map(|(a, b)| {
        wrong_flagged(sub_reference(a, b)).map(|wrong| case::sub_256_borrow(a, b, wrong))
    }));
}

// 1. mul_256_wide

#[test]
fn mul_256_wide_matches_reference() {
    accepted(pairs().map(|(a, b)| case::mul_256_wide_reference(a, b)));
}

#[test]
fn mul_256_wide_rejects_wrong_result() {
    rejected(pairs().flat_map(|(a, b)| {
        wrong_wide(mul_wide(a, b), 256).map(|wrong| case::mul_256_wide(a, b, wrong))
    }));
}

// 2. mul_256_64_wide

#[test]
fn mul_256_64_wide_matches_reference() {
    accepted(values().into_iter().flat_map(|a| {
        words()
            .into_iter()
            .map(move |b| case::mul_256_64_wide_reference(a, b))
    }));
}

#[test]
fn mul_256_64_wide_rejects_wrong_result() {
    rejected(values().into_iter().flat_map(|a| {
        words().into_iter().flat_map(move |b| {
            wrong_wide(mul_wide(a, U256::from(b)), 64)
                .map(|wrong| case::mul_256_64_wide(a, b, wrong))
        })
    }));
}

// 3. mul_256_128_wide

#[test]
fn mul_256_128_wide_matches_reference() {
    accepted(values().into_iter().flat_map(|a| {
        halves()
            .into_iter()
            .map(move |b| case::mul_256_128_wide_reference(a, b))
    }));
}

#[test]
fn mul_256_128_wide_rejects_wrong_result() {
    rejected(values().into_iter().flat_map(|a| {
        halves().into_iter().flat_map(move |b| {
            wrong_wide(mul_wide(a, U256::from(b)), 128)
                .map(|wrong| case::mul_256_128_wide(a, b, wrong))
        })
    }));
}

// 4. mul_512_128_wide

#[test]
fn mul_512_128_wide_matches_reference() {
    accepted(pairs().flat_map(|a| {
        halves()
            .into_iter()
            .map(move |c| case::mul_512_128_wide_reference(a, c))
    }));
}

#[test]
fn mul_512_128_wide_carries_into_top() {
    // (2^512 - 1) * (2^128 - 1) = 2^640 - 2^512 - 2^128 + 1.
    let expected = (
        u128::MAX - 1,
        U256::MAX,
        U256::MAX - U256::from(u128::MAX) + 1,
    );

    case::mul_512_128_wide((U256::MAX, U256::MAX), u128::MAX, expected).accepts();
}

#[test]
fn mul_512_128_wide_rejects_wrong_result() {
    rejected(pairs().flat_map(|a| {
        [1, u128::MAX].into_iter().flat_map(move |c| {
            wrong_640(mul_512_128_reference(a, c)).map(|wrong| case::mul_512_128_wide(a, c, wrong))
        })
    }));
}

// 5. mul_256_128

#[test]
fn mul_256_128_matches_reference() {
    let fitting = values().into_iter().flat_map(|a| {
        halves()
            .into_iter()
            .filter(move |&b| mul_wide(a, U256::from(b)).0.is_zero())
            .map(move |b| case::mul_256_128_reference(a, b))
    });

    accepted(fitting);
}

#[test]
fn mul_256_128_largest_product() {
    // (2^128 + 1) * (2^128 - 1) = 2^256 - 1.
    case::mul_256_128(join(1, 1), u128::MAX, U256::MAX).accepts();
}

#[test]
fn mul_256_128_rejects_overflow() {
    rejected([
        case::mul_256_128_unguarded(U256::MAX, 2),
        case::mul_256_128_unguarded(join(2, 0), u128::MAX),
        case::mul_256_128_unguarded(join(1, 2), u128::MAX),
    ]);
}

#[test]
fn mul_256_128_rejects_wrong_result() {
    rejected([
        case::mul_256_128(U256::from(6), 7, U256::from(43)),
        case::mul_256_128(join(1, 1), u128::MAX, U256::MAX ^ POW_255),
    ]);
}

// Every arm `unwrap`s `expected`.
#[test]
fn rejects_missing_expected() {
    let (two, three) = (U256::from(2), U256::from(3));

    let cases = [
        case::sub_256_borrow_reference(three, two),
        case::mul_256_wide_reference(two, three),
        case::mul_256_64_wide_reference(two, 3),
        case::mul_256_128_wide_reference(two, 3),
        case::mul_512_128_wide_reference((two, three), 3),
        case::mul_256_128_reference(two, 3),
    ];

    check_all(cases.map(|case| (case.without_expected(), PrunedBranch)));
}
