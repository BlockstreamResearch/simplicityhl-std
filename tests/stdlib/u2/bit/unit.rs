use crate::common::case::DispatchCase;
use crate::common::core::Expect::{AssertFailed, PrunedBranch};

use super::case::{self, Case, MAX};

// 0. and_2
#[test]
fn and_2_valid() {
    case::and_2_valid(0, MAX).accepts();
    case::and_2_valid(MAX, MAX).accepts();
    case::and_2_valid(0b01, 0b11).accepts();
}

#[test]
fn and_2_rejects_wrong_expected() {
    Case::and_2(MAX, MAX, 0).rejects(AssertFailed);
    Case::and_2(0, MAX, MAX).rejects(AssertFailed);
}

#[test]
fn and_2_rejects_missing_expected() {
    case::and_2_missing_expected(MAX, MAX).rejects(PrunedBranch);
}

// 1. or_2
#[test]
fn or_2_valid() {
    case::or_2_valid(0, 0).accepts();
    case::or_2_valid(0, MAX).accepts();
    case::or_2_valid(0b01, 0b10).accepts();
}

#[test]
fn or_2_rejects_wrong_expected() {
    Case::or_2(0, 0, MAX).rejects(AssertFailed);
    Case::or_2(0b01, 0b10, 0b01).rejects(AssertFailed);
}

// 2. eq_2
#[test]
fn eq_2_true() {
    Case::eq_2(0, 0, true).accepts();
    Case::eq_2(MAX, MAX, true).accepts();
}

#[test]
fn eq_2_false() {
    Case::eq_2(0, MAX, false).accepts();
    Case::eq_2(MAX, MAX - 1, false).accepts();
}

#[test]
fn eq_2_rejects_wrong_expected() {
    Case::eq_2(MAX, MAX, false).rejects(AssertFailed);
    Case::eq_2(0, MAX, true).rejects(AssertFailed);
}
