use crate::common::case::DispatchCase;
use crate::common::core::Expect::AssertFailed;

use super::case::{self, Case};

// 0. mul_div
#[test]
fn mul_div_32_product_is_u32() {
    case::mul_div_fitting(u32::MAX, 1, 1).accepts();
    case::mul_div_fitting(0, u32::MAX, 1).accepts();
    case::mul_div_fitting(u32::MAX, 0, u32::MAX).accepts();
    case::mul_div_fitting(u32::from(u16::MAX), u32::from(u16::MAX), 1).accepts();
    case::mul_div_fitting(u32::from(u16::MAX), u32::from(u16::MAX), 3).accepts();
}

#[test]
fn mul_div_32_rounds_down() {
    Case::mul_div(7, 1, 2, 3).accepts();
    Case::mul_div(1, 1, u32::MAX, 0).accepts();
}

#[test]
fn mul_div_32_intermediate_overflow() {
    Case::mul_div(u32::MAX, u32::MAX, u32::MAX, u32::MAX).accepts();
    Case::mul_div(u32::MAX, 2, 2, u32::MAX).accepts();
    case::mul_div_fitting(u32::MAX, u32::MAX - 1, u32::MAX - 1).accepts();
}

#[test]
fn mul_div_32_rejects_result_overflow() {
    case::mul_div_overflows(u32::MAX, 2, 1).rejects(AssertFailed);
    case::mul_div_overflows(u32::MAX, u32::MAX, u32::MAX - 1).rejects(AssertFailed);
}

#[test]
fn mul_div_32_rejects_div_by_zero() {
    case::mul_div_by_zero(1, 1).rejects(AssertFailed);
    case::mul_div_by_zero(0, 0).rejects(AssertFailed);
}

#[test]
fn mul_div_32_rejects_wrong_expected() {
    Case::mul_div(6, 7, 2, 20).rejects(AssertFailed);
    Case::mul_div(6, 7, 2, 22).rejects(AssertFailed);
}
