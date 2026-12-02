use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case::{self, Case};

// 0. mul_div
#[test]
fn mul_div_16_product_is_u16() {
    case::mul_div_fitting(u16::MAX, 1, 1).accepts();
    case::mul_div_fitting(0, u16::MAX, 1).accepts();
    case::mul_div_fitting(u16::MAX, 0, u16::MAX).accepts();
    case::mul_div_fitting(u16::from(u8::MAX), u16::from(u8::MAX), 1).accepts();
    case::mul_div_fitting(u16::from(u8::MAX), u16::from(u8::MAX), 3).accepts();
}

#[test]
fn mul_div_16_rounds_down() {
    Case::mul_div(7, 1, 2, 3).accepts();
    Case::mul_div(1, 1, u16::MAX, 0).accepts();
}

#[test]
fn mul_div_16_intermediate_overflow() {
    Case::mul_div(u16::MAX, u16::MAX, u16::MAX, u16::MAX).accepts();
    Case::mul_div(u16::MAX, 2, 2, u16::MAX).accepts();
    case::mul_div_fitting(u16::MAX, u16::MAX - 1, u16::MAX - 1).accepts();
}

#[test]
fn mul_div_16_rejects_result_overflow() {
    case::mul_div_overflows(u16::MAX, 2, 1).rejects(AssertFailed);
    case::mul_div_overflows(u16::MAX, u16::MAX, u16::MAX - 1).rejects(AssertFailed);
}

#[test]
fn mul_div_16_rejects_div_by_zero() {
    case::mul_div_by_zero(1, 1).rejects(AssertFailed);
    case::mul_div_by_zero(0, 0).rejects(AssertFailed);
}

#[test]
fn mul_div_16_rejects_wrong_expected() {
    Case::mul_div(6, 7, 2, 20).rejects(AssertFailed);
    Case::mul_div(6, 7, 2, 22).rejects(AssertFailed);
}
