crate::convert_tests! {
    u2 as u8, exhaustive;
    lossless: [
        u2_to_u8, u2_to_u16, u2_to_u32, u2_to_u64, u2_to_u128, u2_to_u256,
        split_u2_into_u1,
    ];
    narrowing: [safe_u2_to_u1 => u1];
}
