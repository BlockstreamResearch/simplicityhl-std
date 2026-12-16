use simplex::either::Either;
use simplex::simplicityhl::elements::AssetId;
use simplex::simplicityhl::elements::confidential::{
    Asset, AssetBlindingFactor, Value, ValueBlindingFactor,
};
use simplex::simplicityhl::elements::secp256k1_zkp::Secp256k1;

/// `(parity, x)` of a commitment, as a `Confidential1` of the contract.
pub type Confidential1 = (u8, [u8; 32]);

/// A blinded or an explicit amount, as an `Amount1` of the contract.
pub type Amount1 = Either<Confidential1, u64>;

/// A reissuance token amount, as a `TokenAmount1` of the contract.
/// `TokenAmount1` and `Amount1` are interchangeable.
pub type TokenAmount1 = Amount1;

/// The `Amount1` of a blinded amount.
pub fn confidential_amount1(confidential: Confidential1) -> Amount1 {
    Either::Left(confidential)
}

/// The `Amount1` of an explicit `amount`.
pub fn explicit_amount1(amount: u64) -> Amount1 {
    Either::Right(amount)
}

/// The asset and amount commitments of `amount` of `asset`. A zero `asset_bf` commits the amount
/// to the explicit asset's generator, as an output with only a confidential amount does.
pub fn blind(
    asset: AssetId,
    amount: u64,
    asset_bf: AssetBlindingFactor,
    value_bf: ValueBlindingFactor,
) -> (Asset, Value) {
    let secp = Secp256k1::new();

    (
        Asset::new_confidential(&secp, asset, asset_bf),
        Value::new_confidential_from_assetid(&secp, amount, asset, value_bf, asset_bf),
    )
}

/// Decodes a 33-byte point encoding into its parity bit and x coordinate.
pub fn decode_point(data: [u8; 33]) -> Confidential1 {
    let mut coordinate = [0; 32];
    coordinate.copy_from_slice(&data[1..]);
    (data[0] & 1, coordinate)
}
