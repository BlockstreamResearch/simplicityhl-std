crate::convert_tests! {
    u16;
    lossless: [u16_to_u32, u16_to_u64, u16_to_u128, u16_to_u256, split_u16_into_u8];
    narrowing: [safe_u16_to_u1 => u1, safe_u16_to_u8 => u8];
}
