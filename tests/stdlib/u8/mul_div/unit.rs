use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case::{self, Case};

// 0. mul_div
#[test]
fn mul_div_8_product_is_u8() {
    case::mul_div_fitting(u8::MAX, 1, 1).accepts();
    case::mul_div_fitting(0, u8::MAX, 1).accepts();
    case::mul_div_fitting(u8::MAX, 0, u8::MAX).accepts();
    case::mul_div_fitting(15, 17, 1).accepts();
    case::mul_div_fitting(15, 17, 3).accepts();
}

#[test]
fn mul_div_8_rounds_down() {
    Case::mul_div(7, 1, 2, 3).accepts();
    Case::mul_div(1, 1, u8::MAX, 0).accepts();
}

#[test]
fn mul_div_8_intermediate_overflow() {
    Case::mul_div(u8::MAX, u8::MAX, u8::MAX, u8::MAX).accepts();
    Case::mul_div(u8::MAX, 2, 2, u8::MAX).accepts();
    case::mul_div_fitting(u8::MAX, u8::MAX - 1, u8::MAX - 1).accepts();
}

#[test]
fn mul_div_8_rejects_result_overflow() {
    case::mul_div_overflows(u8::MAX, 2, 1).rejects(AssertFailed);
    case::mul_div_overflows(u8::MAX, u8::MAX, u8::MAX - 1).rejects(AssertFailed);
}

#[test]
fn mul_div_8_rejects_div_by_zero() {
    case::mul_div_by_zero(1, 1).rejects(AssertFailed);
    case::mul_div_by_zero(0, 0).rejects(AssertFailed);
}

#[test]
fn mul_div_8_rejects_wrong_expected() {
    Case::mul_div(6, 7, 2, 20).rejects(AssertFailed);
    Case::mul_div(6, 7, 2, 22).rejects(AssertFailed);
}
