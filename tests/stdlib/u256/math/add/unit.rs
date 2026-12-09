use primitive_types::U256;

use crate::common::case::DispatchCase;
use crate::common::core::Expect::PrunedBranch;
use crate::u256::support::{POW_255, halves, pairs, values};
use crate::uint::check::{accepted, check_all, rejected};

use super::case::{self, CARRY, Flagged, NO_CARRY, add_reference};

/// The result with each part wrong in turn: both ends of the value, and the flag.
fn wrong_flagged((flag, value): Flagged) -> [Flagged; 3] {
    [
        (flag, value ^ U256::one()),
        (flag, value ^ POW_255),
        (!flag, value),
    ]
}

// 0. add_256_carry

#[test]
fn add_256_carry_matches_reference() {
    accepted(pairs().map(|(a, b)| case::add_256_carry_reference(a, b)));
}

#[test]
fn add_256_carry_rejects_wrong_result() {
    rejected(pairs().flat_map(|(a, b)| {
        wrong_flagged(add_reference(NO_CARRY, a, b)).map(|wrong| case::add_256_carry(a, b, wrong))
    }));
}

// 1. add_256_128_carry

#[test]
fn add_256_128_carry_matches_reference() {
    accepted(values().into_iter().flat_map(|a| {
        halves()
            .into_iter()
            .map(move |b| case::add_256_128_carry_reference(a, b))
    }));
}

#[test]
fn add_256_128_carry_rejects_wrong_result() {
    rejected(values().into_iter().flat_map(|a| {
        halves().into_iter().flat_map(move |b| {
            wrong_flagged(add_reference(NO_CARRY, a, U256::from(b)))
                .map(|wrong| case::add_256_128_carry(a, b, wrong))
        })
    }));
}

// 2. full_add_256

#[test]
fn full_add_256_matches_reference() {
    accepted(
        pairs().flat_map(|(a, b)| {
            [false, true].map(|carry| case::full_add_256_reference(carry, a, b))
        }),
    );
}

#[test]
fn full_add_256_carry_alone_overflows() {
    case::full_add_256(CARRY, U256::MAX, U256::zero(), (CARRY, U256::zero())).accepts();
}

#[test]
fn full_add_256_rejects_wrong_result() {
    rejected(pairs().flat_map(|(a, b)| {
        [false, true].into_iter().flat_map(move |carry| {
            wrong_flagged(add_reference(carry, a, b))
                .map(|wrong| case::full_add_256(carry, a, b, wrong))
        })
    }));
}

/// The input carry must count: the result without it is wrong by one.
#[test]
fn full_add_256_rejects_ignored_carry() {
    rejected(pairs().map(|(a, b)| case::full_add_256(CARRY, a, b, add_reference(NO_CARRY, a, b))));
}

// Every arm `unwrap`s `expected`.
#[test]
fn rejects_missing_expected() {
    let (one, two) = (U256::one(), U256::from(2));

    let cases = [
        case::add_256_carry_reference(one, two),
        case::add_256_128_carry_reference(one, 2),
        case::full_add_256_reference(CARRY, one, two),
    ];

    check_all(cases.map(|case| (case.without_expected(), PrunedBranch)));
}
