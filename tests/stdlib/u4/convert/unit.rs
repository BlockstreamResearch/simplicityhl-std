use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case::{self, Case, MAX};

// 0. u4_to_u8
#[test]
fn u4_to_u8_preserves_value() {
    case::u4_to_u8_preserves(0).accepts();
    case::u4_to_u8_preserves(1).accepts();
    case::u4_to_u8_preserves(MAX).accepts();
}

#[test]
fn u4_to_u8_rejects_wrong_expected() {
    Case::u4_to_u8(1, 0).rejects(AssertFailed);
    Case::u4_to_u8(0, 1).rejects(AssertFailed);
    Case::u4_to_u8(MAX, MAX - 1).rejects(AssertFailed);
}

// 1. u4_to_u16
#[test]
fn u4_to_u16_preserves_value() {
    case::u4_to_u16_preserves(0).accepts();
    case::u4_to_u16_preserves(1).accepts();
    case::u4_to_u16_preserves(MAX).accepts();
}

#[test]
fn u4_to_u16_rejects_wrong_expected() {
    Case::u4_to_u16(1, 0).rejects(AssertFailed);
    Case::u4_to_u16(0, 1).rejects(AssertFailed);
    Case::u4_to_u16(MAX, MAX - 1).rejects(AssertFailed);
}

// 2. u4_to_u32
#[test]
fn u4_to_u32_preserves_value() {
    case::u4_to_u32_preserves(0).accepts();
    case::u4_to_u32_preserves(1).accepts();
    case::u4_to_u32_preserves(MAX).accepts();
}

#[test]
fn u4_to_u32_rejects_wrong_expected() {
    Case::u4_to_u32(1, 0).rejects(AssertFailed);
    Case::u4_to_u32(0, 1).rejects(AssertFailed);
    Case::u4_to_u32(MAX, MAX - 1).rejects(AssertFailed);
}

// 3. u4_to_u64
#[test]
fn u4_to_u64_preserves_value() {
    case::u4_to_u64_preserves(0).accepts();
    case::u4_to_u64_preserves(1).accepts();
    case::u4_to_u64_preserves(MAX).accepts();
}

#[test]
fn u4_to_u64_rejects_wrong_expected() {
    Case::u4_to_u64(1, 0).rejects(AssertFailed);
    Case::u4_to_u64(0, 1).rejects(AssertFailed);
    Case::u4_to_u64(MAX, MAX - 1).rejects(AssertFailed);
}

// 4. u4_to_u128
#[test]
fn u4_to_u128_preserves_value() {
    case::u4_to_u128_preserves(0).accepts();
    case::u4_to_u128_preserves(1).accepts();
    case::u4_to_u128_preserves(MAX).accepts();
}

#[test]
fn u4_to_u128_rejects_wrong_expected() {
    Case::u4_to_u128(1, 0).rejects(AssertFailed);
    Case::u4_to_u128(0, 1).rejects(AssertFailed);
    Case::u4_to_u128(MAX, MAX - 1).rejects(AssertFailed);
}

// 5. u4_to_u256
#[test]
fn u4_to_u256_preserves_value() {
    case::u4_to_u256_preserves(0).accepts();
    case::u4_to_u256_preserves(1).accepts();
    case::u4_to_u256_preserves(MAX).accepts();
}

#[test]
fn u4_to_u256_rejects_wrong_expected() {
    Case::u4_to_u256(1, 0).rejects(AssertFailed);
    Case::u4_to_u256(0, 1).rejects(AssertFailed);
    Case::u4_to_u256(MAX, MAX - 1).rejects(AssertFailed);
}

// 6. split_u4_into_u1
#[test]
fn split_u4_into_u1_preserves_value() {
    case::split_u4_into_u1_preserves(0).accepts();
    case::split_u4_into_u1_preserves(1).accepts();
    case::split_u4_into_u1_preserves(MAX).accepts();
}

#[test]
fn split_u4_into_u1_rejects_wrong_expected() {
    Case::split_u4_into_u1(1, 0).rejects(AssertFailed);
    Case::split_u4_into_u1(0, 1).rejects(AssertFailed);
    Case::split_u4_into_u1(MAX, MAX - 1).rejects(AssertFailed);
}

// 7. safe_u4_to_u1
#[test]
fn safe_u4_to_u1_preserves_fitting_value() {
    case::safe_u4_to_u1_preserves(0).accepts();
    case::safe_u4_to_u1_preserves(1).accepts();
}

#[test]
fn safe_u4_to_u1_rejects_overflow() {
    case::safe_u4_to_u1_preserves(2).rejects(AssertFailed);
    case::safe_u4_to_u1_preserves(MAX).rejects(AssertFailed);
}

#[test]
fn safe_u4_to_u1_rejects_wrong_expected() {
    Case::safe_u4_to_u1(1, 0).rejects(AssertFailed);
}
