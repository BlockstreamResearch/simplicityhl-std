use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case;

// 0. u1_to_u8
#[test]
fn u1_to_u8_preserves_value() {
    case::u1_to_u8_preserves(0).accepts();
    case::u1_to_u8_preserves(1).accepts();
}

#[test]
fn u1_to_u8_rejects_wrong_expected() {
    case::u1_to_u8(1, 0).rejects(AssertFailed);
    case::u1_to_u8(0, 1).rejects(AssertFailed);
}

// 1. u1_to_u16
#[test]
fn u1_to_u16_preserves_value() {
    case::u1_to_u16_preserves(0).accepts();
    case::u1_to_u16_preserves(1).accepts();
}

#[test]
fn u1_to_u16_rejects_wrong_expected() {
    case::u1_to_u16(1, 0).rejects(AssertFailed);
    case::u1_to_u16(0, 1).rejects(AssertFailed);
}

// 2. u1_to_u32
#[test]
fn u1_to_u32_preserves_value() {
    case::u1_to_u32_preserves(0).accepts();
    case::u1_to_u32_preserves(1).accepts();
}

#[test]
fn u1_to_u32_rejects_wrong_expected() {
    case::u1_to_u32(1, 0).rejects(AssertFailed);
    case::u1_to_u32(0, 1).rejects(AssertFailed);
}

// 3. u1_to_u64
#[test]
fn u1_to_u64_preserves_value() {
    case::u1_to_u64_preserves(0).accepts();
    case::u1_to_u64_preserves(1).accepts();
}

#[test]
fn u1_to_u64_rejects_wrong_expected() {
    case::u1_to_u64(1, 0).rejects(AssertFailed);
    case::u1_to_u64(0, 1).rejects(AssertFailed);
}

// 4. u1_to_u128
#[test]
fn u1_to_u128_preserves_value() {
    case::u1_to_u128_preserves(0).accepts();
    case::u1_to_u128_preserves(1).accepts();
}

#[test]
fn u1_to_u128_rejects_wrong_expected() {
    case::u1_to_u128(1, 0).rejects(AssertFailed);
    case::u1_to_u128(0, 1).rejects(AssertFailed);
}

// 5. u1_to_u256
#[test]
fn u1_to_u256_preserves_value() {
    case::u1_to_u256_preserves(0).accepts();
    case::u1_to_u256_preserves(1).accepts();
}

#[test]
fn u1_to_u256_rejects_wrong_expected() {
    case::u1_to_u256(1, 0).rejects(AssertFailed);
    case::u1_to_u256(0, 1).rejects(AssertFailed);
}

// 6. u1_to_bool
#[test]
fn u1_to_bool_preserves_value() {
    case::u1_to_bool_preserves(0).accepts();
    case::u1_to_bool_preserves(1).accepts();
}

#[test]
fn u1_to_bool_rejects_wrong_expected() {
    case::u1_to_bool(1, 0).rejects(AssertFailed);
    case::u1_to_bool(0, 1).rejects(AssertFailed);
}
