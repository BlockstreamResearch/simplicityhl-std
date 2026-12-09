crate::convert_tests! {
    u256 as crate::common::u256_wrapper::U256Wrapper;
    lossless: [
        split_u256_into_u8,
        split_u256_into_u16,
        split_u256_into_u32,
        split_u256_into_u64,
        split_u256_into_u128,
    ];
    narrowing: [
        safe_u256_to_u1 => u1,
        safe_u256_to_u8 => u8,
        safe_u256_to_u16 => u16,
        safe_u256_to_u32 => u32,
        safe_u256_to_u64 => u64,
        safe_u256_to_u128 => u128,
    ];
}
