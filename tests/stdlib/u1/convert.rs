crate::convert_tests! {
    u1 as u8, exhaustive;
    lossless: [u1_to_u8, u1_to_u16, u1_to_u32, u1_to_u64, u1_to_u128, u1_to_u256, u1_to_bool];
    narrowing: [];
}
