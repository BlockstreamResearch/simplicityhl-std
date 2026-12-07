crate::convert_tests! {
    u128;
    lossless: [u128_to_u256, split_u128_into_u8, split_u128_into_u16, split_u128_into_u32, split_u128_into_u64];
    narrowing: [
        safe_u128_to_u1 => u1,
        safe_u128_to_u8 => u8,
        safe_u128_to_u16 => u16,
        safe_u128_to_u32 => u32,
        safe_u128_to_u64 => u64,
    ];
}
