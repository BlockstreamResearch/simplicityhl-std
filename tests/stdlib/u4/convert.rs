crate::convert_tests! {
    u4 as u8, exhaustive;
    lossless: [
        u4_to_u8, u4_to_u16, u4_to_u32, u4_to_u64, u4_to_u128, u4_to_u256,
        split_u4_into_u1,
    ];
    narrowing: [safe_u4_to_u1 => u1];
}
