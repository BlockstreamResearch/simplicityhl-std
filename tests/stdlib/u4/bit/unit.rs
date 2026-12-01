use crate::common::case::DispatchCase;
use crate::common::core::Expect::{AssertFailed, PrunedBranch};

use super::case::{self, Case, MAX};

// 0. and_4
#[test]
fn and_4_valid() {
    case::and_4_valid(0, MAX).accepts();
    case::and_4_valid(MAX, MAX).accepts();
    case::and_4_valid(0b01, 0b11).accepts();
}

#[test]
fn and_4_rejects_wrong_expected() {
    Case::and_4(MAX, MAX, 0).rejects(AssertFailed);
    Case::and_4(0, MAX, MAX).rejects(AssertFailed);
}

#[test]
fn and_4_rejects_missing_expected() {
    case::and_4_missing_expected(MAX, MAX).rejects(PrunedBranch);
}

// 1. or_4
#[test]
fn or_4_valid() {
    case::or_4_valid(0, 0).accepts();
    case::or_4_valid(0, MAX).accepts();
    case::or_4_valid(0b01, 0b10).accepts();
}

#[test]
fn or_4_rejects_wrong_expected() {
    Case::or_4(0, 0, MAX).rejects(AssertFailed);
    Case::or_4(0b01, 0b10, 0b01).rejects(AssertFailed);
}

// 2. eq_4
#[test]
fn eq_4_true() {
    Case::eq_4(0, 0, true).accepts();
    Case::eq_4(MAX, MAX, true).accepts();
}

#[test]
fn eq_4_false() {
    Case::eq_4(0, MAX, false).accepts();
    Case::eq_4(MAX, MAX - 1, false).accepts();
}

#[test]
fn eq_4_rejects_wrong_expected() {
    Case::eq_4(MAX, MAX, false).rejects(AssertFailed);
    Case::eq_4(0, MAX, true).rejects(AssertFailed);
}
