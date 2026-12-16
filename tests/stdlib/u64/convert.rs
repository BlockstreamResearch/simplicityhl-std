crate::convert_tests! {
    u64;
    lossless: [u64_to_u128, u64_to_u256, split_u64_into_u8, split_u64_into_u16, split_u64_into_u32];
    narrowing: [
        safe_u64_to_u1 => u1, safe_u64_to_u8 => u8, safe_u64_to_u16 => u16, safe_u64_to_u32 => u32,
    ];
}
