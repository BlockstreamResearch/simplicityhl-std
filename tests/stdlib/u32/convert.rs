crate::convert_tests! {
    u32;
    lossless: [u32_to_u64, u32_to_u128, u32_to_u256, split_u32_into_u8, split_u32_into_u16];
    narrowing: [safe_u32_to_u1 => u1, safe_u32_to_u8 => u8, safe_u32_to_u16 => u16];
}
