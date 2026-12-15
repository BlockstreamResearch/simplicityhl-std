use simplex::either::Either;

use crate::common::case::DispatchCase;
use crate::common::core::Expect::{AssertFailed, PrunedBranch};
use crate::common::issuance_utils::{
    Amount1, ISSUANCE_AMOUNT, MISSING, REISSUANCE_AMOUNT, ReferenceTxInput, TOKEN_AMOUNT,
    reference_issuance,
};
use crate::utxo::asserts::issuance::case;

const IS_REISSUANCE: bool = true;
const NOT_REISSUANCE: bool = false;

const WRONG_U256: [u8; 32] = [0xAB; 32];
const WRONG_CONFIDENTIAL: (u8, [u8; 32]) = (0, [0xAB; 32]);

/// The `Amount1` of an explicit amount.
fn explicit(amount: u64) -> Amount1 {
    Either::Right(amount)
}

/// The `Amount1` of a confidential amount; no issuance in the reference transaction has one.
fn confidential() -> Amount1 {
    Either::Left(WRONG_CONFIDENTIAL)
}

// 0. assert_kind_of_issuance
#[test]
fn assert_kind_of_issuance_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    let new_issuance_kind = Some(NOT_REISSUANCE);

    // Issues the asset only.
    case::assert_kind_of_issuance(issuance.get_idx(), new_issuance_kind).accepts();

    // Issues the asset and reissuance tokens.
    case::assert_kind_of_issuance(issuance_with_token.get_idx(), new_issuance_kind).accepts();

    // Issues reissuance tokens only.
    case::assert_kind_of_issuance(token_only.get_idx(), new_issuance_kind).accepts();
}

#[test]
fn assert_kind_of_issuance_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let reissuance_kind = Some(IS_REISSUANCE);

    case::assert_kind_of_issuance(reissuance.get_idx(), reissuance_kind).accepts();
}

#[test]
fn assert_kind_of_issuance_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    let no_issuance_kind = None;

    // Inputs that issue nothing.
    case::assert_kind_of_issuance(program.get_idx(), no_issuance_kind).accepts();
    case::assert_kind_of_issuance(plain.get_idx(), no_issuance_kind).accepts();

    // Inputs that do not exist.
    case::assert_kind_of_issuance(ReferenceTxInput::COUNT, no_issuance_kind).accepts();
    case::assert_kind_of_issuance(MISSING, no_issuance_kind).accepts();
}

#[test]
fn assert_kind_of_issuance_rejects_wrong_kind() {
    let issuance = ReferenceTxInput::Issuance;
    let reissuance = ReferenceTxInput::Reissuance;
    let plain = ReferenceTxInput::Plain;

    let new_issuance_kind = Some(NOT_REISSUANCE);
    let reissuance_kind = Some(IS_REISSUANCE);
    let no_issuance_kind = None;

    // A new issuance reported as a reissuance or as no issuance.
    case::assert_kind_of_issuance(issuance.get_idx(), reissuance_kind).rejects(AssertFailed);
    case::assert_kind_of_issuance(issuance.get_idx(), no_issuance_kind).rejects(AssertFailed);

    // A reissuance reported as a new issuance or as no issuance.
    case::assert_kind_of_issuance(reissuance.get_idx(), new_issuance_kind).rejects(AssertFailed);
    case::assert_kind_of_issuance(reissuance.get_idx(), no_issuance_kind).rejects(AssertFailed);

    // No issuance reported as a new issuance or as a reissuance.
    case::assert_kind_of_issuance(MISSING, new_issuance_kind).rejects(AssertFailed);
    case::assert_kind_of_issuance(MISSING, reissuance_kind).rejects(AssertFailed);
    case::assert_kind_of_issuance(plain.get_idx(), new_issuance_kind).rejects(AssertFailed);
    case::assert_kind_of_issuance(plain.get_idx(), reissuance_kind).rejects(AssertFailed);
}

// 1. assert_issuance
#[test]
fn assert_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    case::assert_issuance(issuance.get_idx()).accepts();

    // Issues the asset and reissuance tokens.
    case::assert_issuance(issuance_with_token.get_idx()).accepts();

    // Issues reissuance tokens only.
    case::assert_issuance(token_only.get_idx()).accepts();
}

#[test]
fn assert_issuance_rejects() {
    let reissuance = ReferenceTxInput::Reissuance;
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // A reissuance is not a new issuance.
    case::assert_issuance(reissuance.get_idx()).rejects(AssertFailed);

    // Inputs that issue nothing.
    case::assert_issuance(program.get_idx()).rejects(AssertFailed);
    case::assert_issuance(plain.get_idx()).rejects(AssertFailed);

    // Inputs that do not exist.
    case::assert_issuance(ReferenceTxInput::COUNT).rejects(AssertFailed);
    case::assert_issuance(MISSING).rejects(AssertFailed);
}

// 2. assert_reissuance
#[test]
fn assert_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::assert_reissuance(reissuance.get_idx()).accepts();
}

#[test]
fn assert_reissuance_rejects() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // New issuances are not reissuances.
    case::assert_reissuance(issuance.get_idx()).rejects(AssertFailed);
    case::assert_reissuance(issuance_with_token.get_idx()).rejects(AssertFailed);
    case::assert_reissuance(token_only.get_idx()).rejects(AssertFailed);

    // Inputs that issue nothing.
    case::assert_reissuance(program.get_idx()).rejects(AssertFailed);
    case::assert_reissuance(plain.get_idx()).rejects(AssertFailed);

    // Inputs that do not exist.
    case::assert_reissuance(ReferenceTxInput::COUNT).rejects(AssertFailed);
    case::assert_reissuance(MISSING).rejects(AssertFailed);
}

// 3. assert_issuance_asset_id
#[test]
fn assert_issuance_asset_id_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    let asset_id = reference_issuance(issuance).asset_id;
    case::assert_issuance_asset_id(issuance.get_idx(), asset_id).accepts();

    // Issues the asset and reissuance tokens.
    let asset_id = reference_issuance(issuance_with_token).asset_id;
    case::assert_issuance_asset_id(issuance_with_token.get_idx(), asset_id).accepts();

    // Issues reissuance tokens only: the asset ID exists all the same.
    let asset_id = reference_issuance(token_only).asset_id;
    case::assert_issuance_asset_id(token_only.get_idx(), asset_id).accepts();
}

#[test]
fn assert_issuance_asset_id_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let asset_id = reference_issuance(reissuance).asset_id;
    case::assert_issuance_asset_id(reissuance.get_idx(), asset_id).accepts();
}

#[test]
fn assert_issuance_asset_id_rejects_wrong_asset() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let other_issuance = ReferenceTxInput::Issuance;

    let index = issuance_with_token.get_idx();

    // 0 for an input that issues something.
    case::assert_issuance_asset_id(index, [0; 32]).rejects(AssertFailed);

    // An arbitrary value.
    case::assert_issuance_asset_id(index, WRONG_U256).rejects(AssertFailed);

    // The reissuance token of the same issuance.
    let token_id = reference_issuance(issuance_with_token).token_id;
    case::assert_issuance_asset_id(index, token_id).rejects(AssertFailed);

    // The asset of another issuance.
    let other_asset_id = reference_issuance(other_issuance).asset_id;
    case::assert_issuance_asset_id(index, other_asset_id).rejects(AssertFailed);
}

#[test]
fn assert_issuance_asset_id_no_issuance_rejects() {
    let issuance = ReferenceTxInput::Issuance;
    let plain = ReferenceTxInput::Plain;
    let program = ReferenceTxInput::Program;

    let asset_id = reference_issuance(issuance).asset_id;

    // Inputs that issue nothing.
    case::assert_issuance_asset_id(plain.get_idx(), asset_id).rejects(PrunedBranch);
    case::assert_issuance_asset_id(program.get_idx(), asset_id).rejects(PrunedBranch);

    // An input that does not exist.
    case::assert_issuance_asset_id(MISSING, asset_id).rejects(PrunedBranch);
    case::assert_issuance_asset_id(ReferenceTxInput::COUNT, asset_id).rejects(PrunedBranch);
}

// 4. assert_reissuance_token
#[test]
fn assert_reissuance_token_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only: the token ID exists all the same.
    let token_id = reference_issuance(issuance).token_id;
    case::assert_reissuance_token(issuance.get_idx(), token_id).accepts();

    // Issues the asset and reissuance tokens.
    let token_id = reference_issuance(issuance_with_token).token_id;
    case::assert_reissuance_token(issuance_with_token.get_idx(), token_id).accepts();

    // Issues reissuance tokens only.
    let token_id = reference_issuance(token_only).token_id;
    case::assert_reissuance_token(token_only.get_idx(), token_id).accepts();
}

#[test]
fn assert_reissuance_token_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let token_id = reference_issuance(reissuance).token_id;
    case::assert_reissuance_token(reissuance.get_idx(), token_id).accepts();
}

#[test]
fn assert_reissuance_token_rejects_wrong_token() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let other_issuance = ReferenceTxInput::TokenOnly;

    let index = issuance_with_token.get_idx();

    // 0 for an input that issues something.
    case::assert_reissuance_token(index, [0; 32]).rejects(AssertFailed);

    // An arbitrary value.
    case::assert_reissuance_token(index, WRONG_U256).rejects(AssertFailed);

    // The asset of the same issuance.
    let asset_id = reference_issuance(issuance_with_token).asset_id;
    case::assert_reissuance_token(index, asset_id).rejects(AssertFailed);

    // The reissuance token of another issuance.
    let other_token_id = reference_issuance(other_issuance).token_id;
    case::assert_reissuance_token(index, other_token_id).rejects(AssertFailed);
}

#[test]
fn assert_reissuance_token_no_issuance_rejects() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let plain = ReferenceTxInput::Plain;
    let program = ReferenceTxInput::Program;

    let token_id = reference_issuance(issuance_with_token).token_id;

    // Inputs that issue nothing.
    case::assert_reissuance_token(program.get_idx(), WRONG_U256).rejects(PrunedBranch);
    case::assert_reissuance_token(plain.get_idx(), token_id).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_reissuance_token(ReferenceTxInput::COUNT, WRONG_U256).rejects(PrunedBranch);
    case::assert_reissuance_token(MISSING, token_id).rejects(PrunedBranch);
}

// 5. assert_issuance_entropy
/// A new issuance derives its entropy from the outpoint it spends and its contract hash.
#[test]
fn assert_issuance_entropy_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    let entropy = reference_issuance(issuance).entropy;
    case::assert_issuance_entropy(issuance.get_idx(), entropy).accepts();

    // Issues the asset and reissuance tokens.
    let entropy = reference_issuance(issuance_with_token).entropy;
    case::assert_issuance_entropy(issuance_with_token.get_idx(), entropy).accepts();

    // Issues reissuance tokens only.
    let entropy = reference_issuance(token_only).entropy;
    case::assert_issuance_entropy(token_only.get_idx(), entropy).accepts();
}

/// A reissuance carries the entropy of the original issuance as it is.
#[test]
fn assert_issuance_entropy_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let entropy = reference_issuance(reissuance).entropy;
    case::assert_issuance_entropy(reissuance.get_idx(), entropy).accepts();
}

#[test]
fn assert_issuance_entropy_rejects_wrong_entropy() {
    let issuance = ReferenceTxInput::Issuance;
    let other_issuance = ReferenceTxInput::IssuanceWithToken;

    let index = issuance.get_idx();

    // 0 for an input that issues something.
    case::assert_issuance_entropy(index, [0; 32]).rejects(AssertFailed);

    // An arbitrary value.
    case::assert_issuance_entropy(index, WRONG_U256).rejects(AssertFailed);

    // The asset derived from that entropy.
    let asset_id = reference_issuance(issuance).asset_id;
    case::assert_issuance_entropy(index, asset_id).rejects(AssertFailed);

    // The entropy of another issuance.
    let other_entropy = reference_issuance(other_issuance).entropy;
    case::assert_issuance_entropy(index, other_entropy).rejects(AssertFailed);
}

#[test]
fn assert_issuance_entropy_no_issuance_rejects() {
    let issuance = ReferenceTxInput::Issuance;
    let plain = ReferenceTxInput::Plain;
    let program = ReferenceTxInput::Program;

    let entropy = reference_issuance(issuance).entropy;

    // Inputs that issue nothing.
    case::assert_issuance_entropy(program.get_idx(), entropy).rejects(PrunedBranch);
    case::assert_issuance_entropy(plain.get_idx(), entropy).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_issuance_entropy(ReferenceTxInput::COUNT, entropy).rejects(PrunedBranch);
    case::assert_issuance_entropy(MISSING, entropy).rejects(PrunedBranch);
}

// 6. assert_issuance_asset_amount
#[test]
fn assert_issuance_asset_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;

    // Issues the asset only.
    case::assert_issuance_asset_amount(issuance.get_idx(), explicit(ISSUANCE_AMOUNT)).accepts();

    // Issues the asset and reissuance tokens.
    case::assert_issuance_asset_amount(issuance_with_token.get_idx(), explicit(ISSUANCE_AMOUNT))
        .accepts();
}

/// An issuance of reissuance tokens only issues an explicit zero of the asset.
#[test]
fn assert_issuance_asset_amount_token_only() {
    let token_only = ReferenceTxInput::TokenOnly;

    case::assert_issuance_asset_amount(token_only.get_idx(), explicit(0)).accepts();
}

#[test]
fn assert_issuance_asset_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::assert_issuance_asset_amount(reissuance.get_idx(), explicit(REISSUANCE_AMOUNT)).accepts();
}

#[test]
fn assert_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_issuance_asset_amount(program.get_idx(), explicit(0)).rejects(PrunedBranch);
    case::assert_issuance_asset_amount(plain.get_idx(), confidential()).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_issuance_asset_amount(ReferenceTxInput::COUNT, explicit(0)).rejects(PrunedBranch);
    case::assert_issuance_asset_amount(MISSING, confidential()).rejects(PrunedBranch);
}

#[test]
fn assert_issuance_asset_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;

    let index = issuance_with_token.get_idx();

    // 0 for an input that issues something.
    case::assert_issuance_asset_amount(index, explicit(0)).rejects(AssertFailed);

    // One more than issued.
    case::assert_issuance_asset_amount(index, explicit(ISSUANCE_AMOUNT + 1)).rejects(AssertFailed);

    // The reissuance tokens issued alongside.
    case::assert_issuance_asset_amount(index, explicit(TOKEN_AMOUNT)).rejects(AssertFailed);

    // A confidential amount for an explicit one.
    case::assert_issuance_asset_amount(index, confidential()).rejects(AssertFailed);
}

// 7. assert_confidential_issuance_asset_amount
#[test]
fn assert_confidential_issuance_asset_amount_explicit_amount() {
    // Simplex only builds explicit issuance amounts, so every input fails before comparing.

    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let reissuance = ReferenceTxInput::Reissuance;

    // New issuances.
    case::assert_confidential_issuance_asset_amount(issuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_issuance_asset_amount(
        issuance_with_token.get_idx(),
        WRONG_CONFIDENTIAL,
    )
    .rejects(PrunedBranch);
    case::assert_confidential_issuance_asset_amount(token_only.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // A reissuance.
    case::assert_confidential_issuance_asset_amount(reissuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

#[test]
fn assert_confidential_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_confidential_issuance_asset_amount(program.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_issuance_asset_amount(plain.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_confidential_issuance_asset_amount(ReferenceTxInput::COUNT, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_issuance_asset_amount(MISSING, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

// 8. assert_explicit_issuance_asset_amount
#[test]
fn assert_explicit_issuance_asset_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    case::assert_explicit_issuance_asset_amount(issuance.get_idx(), ISSUANCE_AMOUNT).accepts();

    // Issues the asset and reissuance tokens.
    case::assert_explicit_issuance_asset_amount(issuance_with_token.get_idx(), ISSUANCE_AMOUNT)
        .accepts();

    // Issues reissuance tokens only: an explicit zero of the asset.
    case::assert_explicit_issuance_asset_amount(token_only.get_idx(), 0).accepts();
}

#[test]
fn assert_explicit_issuance_asset_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::assert_explicit_issuance_asset_amount(reissuance.get_idx(), REISSUANCE_AMOUNT).accepts();
}

#[test]
fn assert_explicit_issuance_asset_amount_rejects_wrong_amount() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let reissuance = ReferenceTxInput::Reissuance;

    // One more than issued.
    case::assert_explicit_issuance_asset_amount(issuance.get_idx(), ISSUANCE_AMOUNT + 1)
        .rejects(AssertFailed);

    // The reissuance tokens issued alongside.
    case::assert_explicit_issuance_asset_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT)
        .rejects(AssertFailed);

    // The amount of a new issuance, for a reissuance.
    case::assert_explicit_issuance_asset_amount(reissuance.get_idx(), ISSUANCE_AMOUNT)
        .rejects(AssertFailed);
}

#[test]
fn assert_explicit_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_explicit_issuance_asset_amount(program.get_idx(), 0).rejects(PrunedBranch);
    case::assert_explicit_issuance_asset_amount(plain.get_idx(), 0).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_explicit_issuance_asset_amount(ReferenceTxInput::COUNT, 0).rejects(PrunedBranch);
    case::assert_explicit_issuance_asset_amount(MISSING, 0).rejects(PrunedBranch);
}

// 9. assert_reissuance_token_amount
#[test]
fn assert_reissuance_token_amount_new_issuance() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset and reissuance tokens.
    case::assert_reissuance_token_amount(issuance_with_token.get_idx(), explicit(TOKEN_AMOUNT))
        .accepts();

    // Issues reissuance tokens only.
    case::assert_reissuance_token_amount(token_only.get_idx(), explicit(TOKEN_AMOUNT)).accepts();
}

/// A new issuance without reissuance tokens issues an explicit zero of them.
#[test]
fn assert_reissuance_token_amount_without_token() {
    let issuance = ReferenceTxInput::Issuance;

    case::assert_reissuance_token_amount(issuance.get_idx(), explicit(0)).accepts();
}

/// A reissuance issues no reissuance tokens.
#[test]
fn assert_reissuance_token_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::assert_reissuance_token_amount(reissuance.get_idx(), explicit(0)).accepts();
}

#[test]
fn assert_reissuance_token_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_reissuance_token_amount(program.get_idx(), explicit(0)).rejects(PrunedBranch);
    case::assert_reissuance_token_amount(plain.get_idx(), confidential()).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_reissuance_token_amount(ReferenceTxInput::COUNT, explicit(0))
        .rejects(PrunedBranch);
    case::assert_reissuance_token_amount(MISSING, confidential()).rejects(PrunedBranch);
}

#[test]
fn assert_reissuance_token_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;

    let index = issuance_with_token.get_idx();

    // 0 for an input that issues something.
    case::assert_reissuance_token_amount(index, explicit(0)).rejects(AssertFailed);

    // One more than issued.
    case::assert_reissuance_token_amount(index, explicit(TOKEN_AMOUNT + 1)).rejects(AssertFailed);

    // The asset issued alongside.
    case::assert_reissuance_token_amount(index, explicit(ISSUANCE_AMOUNT)).rejects(AssertFailed);

    // A confidential amount for an explicit one.
    case::assert_reissuance_token_amount(index, confidential()).rejects(AssertFailed);
}

// 10. assert_confidential_reissuance_token_amount
#[test]
fn assert_confidential_reissuance_token_amount_explicit_amount() {
    // Simplex only builds explicit issuance amounts, so no case reads a confidential one.
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let reissuance = ReferenceTxInput::Reissuance;

    // New issuances.
    case::assert_confidential_reissuance_token_amount(issuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_reissuance_token_amount(
        issuance_with_token.get_idx(),
        WRONG_CONFIDENTIAL,
    )
    .rejects(PrunedBranch);
    case::assert_confidential_reissuance_token_amount(token_only.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // A reissuance.
    case::assert_confidential_reissuance_token_amount(reissuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

#[test]
fn assert_confidential_reissuance_token_amount_no_issuance() {
    // Simplex only builds explicit issuance amounts, so no case reads a confidential one.
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_confidential_reissuance_token_amount(program.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_reissuance_token_amount(plain.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_confidential_reissuance_token_amount(ReferenceTxInput::COUNT, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::assert_confidential_reissuance_token_amount(MISSING, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

// 11. assert_explicit_reissuance_token_amount
#[test]
fn assert_explicit_reissuance_token_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only: an explicit zero of reissuance tokens.
    case::assert_explicit_reissuance_token_amount(issuance.get_idx(), 0).accepts();

    // Issues the asset and reissuance tokens.
    case::assert_explicit_reissuance_token_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT)
        .accepts();

    // Issues reissuance tokens only.
    case::assert_explicit_reissuance_token_amount(token_only.get_idx(), TOKEN_AMOUNT).accepts();
}

/// A reissuance issues no reissuance tokens.
#[test]
fn assert_explicit_reissuance_token_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::assert_explicit_reissuance_token_amount(reissuance.get_idx(), 0).accepts();
}

#[test]
fn assert_explicit_reissuance_token_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let reissuance = ReferenceTxInput::Reissuance;

    // One more than issued.
    case::assert_explicit_reissuance_token_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT + 1)
        .rejects(AssertFailed);

    // The asset issued alongside.
    case::assert_explicit_reissuance_token_amount(issuance_with_token.get_idx(), ISSUANCE_AMOUNT)
        .rejects(AssertFailed);

    // Reissuance tokens for a reissuance, which issues none.
    case::assert_explicit_reissuance_token_amount(reissuance.get_idx(), TOKEN_AMOUNT)
        .rejects(AssertFailed);
}

#[test]
fn assert_explicit_reissuance_token_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::assert_explicit_reissuance_token_amount(program.get_idx(), 0).rejects(PrunedBranch);
    case::assert_explicit_reissuance_token_amount(plain.get_idx(), 0).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::assert_explicit_reissuance_token_amount(ReferenceTxInput::COUNT, 0).rejects(PrunedBranch);
    case::assert_explicit_reissuance_token_amount(MISSING, 0).rejects(PrunedBranch);
}
