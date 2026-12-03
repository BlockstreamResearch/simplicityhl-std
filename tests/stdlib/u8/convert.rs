crate::convert_tests! {
    u8;
    lossless: [u8_to_u16, u8_to_u32, u8_to_u64, u8_to_u128, u8_to_u256, split_u8_into_u1];
    narrowing: [safe_u8_to_u1 => u1];
}
