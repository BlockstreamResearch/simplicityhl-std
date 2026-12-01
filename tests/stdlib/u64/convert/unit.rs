use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case::{self, Case};

// 0. u64_to_u128
#[test]
fn u64_to_u128_preserves_value() {
    case::u64_to_u128_preserves(0).accepts();
    case::u64_to_u128_preserves(1).accepts();
    case::u64_to_u128_preserves(u64::MAX).accepts();
}

#[test]
fn u64_to_u128_rejects_wrong_expected() {
    Case::u64_to_u128(1, 0).rejects(AssertFailed);
    Case::u64_to_u128(0, 1).rejects(AssertFailed);
    Case::u64_to_u128(u64::MAX, u64::MAX - 1).rejects(AssertFailed);
}

// 1. u64_to_u256
#[test]
fn u64_to_u256_preserves_value() {
    case::u64_to_u256_preserves(0).accepts();
    case::u64_to_u256_preserves(1).accepts();
    case::u64_to_u256_preserves(u64::MAX).accepts();
}

#[test]
fn u64_to_u256_rejects_wrong_expected() {
    Case::u64_to_u256(1, 0).rejects(AssertFailed);
    Case::u64_to_u256(0, 1).rejects(AssertFailed);
    Case::u64_to_u256(u64::MAX, u64::MAX - 1).rejects(AssertFailed);
}

// 2. split_u64_into_u8
#[test]
fn split_u64_into_u8_preserves_value() {
    case::split_u64_into_u8_preserves(0).accepts();
    case::split_u64_into_u8_preserves(1).accepts();
    case::split_u64_into_u8_preserves(u64::MAX).accepts();
}

#[test]
fn split_u64_into_u8_rejects_wrong_expected() {
    Case::split_u64_into_u8(1, 0).rejects(AssertFailed);
    Case::split_u64_into_u8(0, 1).rejects(AssertFailed);
    Case::split_u64_into_u8(u64::MAX, u64::MAX - 1).rejects(AssertFailed);
}

// 3. split_u64_into_u16
#[test]
fn split_u64_into_u16_preserves_value() {
    case::split_u64_into_u16_preserves(0).accepts();
    case::split_u64_into_u16_preserves(1).accepts();
    case::split_u64_into_u16_preserves(u64::MAX).accepts();
}

#[test]
fn split_u64_into_u16_rejects_wrong_expected() {
    Case::split_u64_into_u16(1, 0).rejects(AssertFailed);
    Case::split_u64_into_u16(0, 1).rejects(AssertFailed);
    Case::split_u64_into_u16(u64::MAX, u64::MAX - 1).rejects(AssertFailed);
}

// 4. split_u64_into_u32
#[test]
fn split_u64_into_u32_preserves_value() {
    case::split_u64_into_u32_preserves(0).accepts();
    case::split_u64_into_u32_preserves(1).accepts();
    case::split_u64_into_u32_preserves(u64::MAX).accepts();
}

#[test]
fn split_u64_into_u32_rejects_wrong_expected() {
    Case::split_u64_into_u32(1, 0).rejects(AssertFailed);
    Case::split_u64_into_u32(0, 1).rejects(AssertFailed);
    Case::split_u64_into_u32(u64::MAX, u64::MAX - 1).rejects(AssertFailed);
}

// 5. safe_u64_to_u1
#[test]
fn safe_u64_to_u1_preserves_fitting_value() {
    case::safe_u64_to_u1_preserves(0).accepts();
    case::safe_u64_to_u1_preserves(1).accepts();
}

#[test]
fn safe_u64_to_u1_rejects_overflow() {
    case::safe_u64_to_u1_preserves(2).rejects(AssertFailed);
    case::safe_u64_to_u1_preserves(u64::MAX).rejects(AssertFailed);
}

#[test]
fn safe_u64_to_u1_rejects_wrong_expected() {
    Case::safe_u64_to_u1(1, 0).rejects(AssertFailed);
}

// 6. safe_u64_to_u8
#[test]
fn safe_u64_to_u8_preserves_fitting_value() {
    case::safe_u64_to_u8_preserves(0).accepts();
    case::safe_u64_to_u8_preserves(u64::from(u8::MAX)).accepts();
}

#[test]
fn safe_u64_to_u8_rejects_overflow() {
    case::safe_u64_to_u8_preserves(u64::from(u8::MAX) + 1).rejects(AssertFailed);
    case::safe_u64_to_u8_preserves(u64::MAX).rejects(AssertFailed);
}

#[test]
fn safe_u64_to_u8_rejects_wrong_expected() {
    Case::safe_u64_to_u8(1, 0).rejects(AssertFailed);
}

// 7. safe_u64_to_u16
#[test]
fn safe_u64_to_u16_preserves_fitting_value() {
    case::safe_u64_to_u16_preserves(0).accepts();
    case::safe_u64_to_u16_preserves(u64::from(u16::MAX)).accepts();
}

#[test]
fn safe_u64_to_u16_rejects_overflow() {
    case::safe_u64_to_u16_preserves(u64::from(u16::MAX) + 1).rejects(AssertFailed);
    case::safe_u64_to_u16_preserves(u64::MAX).rejects(AssertFailed);
}

#[test]
fn safe_u64_to_u16_rejects_wrong_expected() {
    Case::safe_u64_to_u16(1, 0).rejects(AssertFailed);
}

// 8. safe_u64_to_u32
#[test]
fn safe_u64_to_u32_preserves_fitting_value() {
    case::safe_u64_to_u32_preserves(0).accepts();
    case::safe_u64_to_u32_preserves(u64::from(u32::MAX)).accepts();
}

#[test]
fn safe_u64_to_u32_rejects_overflow() {
    case::safe_u64_to_u32_preserves(u64::from(u32::MAX) + 1).rejects(AssertFailed);
    case::safe_u64_to_u32_preserves(u64::MAX).rejects(AssertFailed);
}

#[test]
fn safe_u64_to_u32_rejects_wrong_expected() {
    Case::safe_u64_to_u32(1, 0).rejects(AssertFailed);
}
