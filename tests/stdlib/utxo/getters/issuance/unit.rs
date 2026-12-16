use crate::common::case::DispatchCase;
use crate::common::confidential::{Confidential1, confidential_amount1, explicit_amount1};
use crate::common::core::Expect::{AssertFailed, PrunedBranch};
use crate::utxo::getters::issuance::case;
use crate::utxo::getters::issuance::issuance_utils::{
    ISSUANCE_AMOUNT, REISSUANCE_AMOUNT, ReferenceTxInput, TOKEN_AMOUNT, reference_issuance,
};
use crate::utxo::tx_utils::MISSING;

const IS_ISSUANCE: bool = true;
const NOT_ISSUANCE: bool = false;

const IS_REISSUANCE: bool = true;
const NOT_REISSUANCE: bool = false;

const WRONG_U256: [u8; 32] = [0xAB; 32];
const WRONG_CONFIDENTIAL: Confidential1 = (0, [0xAB; 32]);

// 0. kind_of_issuance

#[test]
fn kind_of_issuance_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    let new_issuance_kind = Some(NOT_REISSUANCE);

    // Issues the asset only.
    case::kind_of_issuance(issuance.get_idx(), new_issuance_kind).accepts();

    // Issues the asset and reissuance tokens.
    case::kind_of_issuance(issuance_with_token.get_idx(), new_issuance_kind).accepts();

    // Issues reissuance tokens only.
    case::kind_of_issuance(token_only.get_idx(), new_issuance_kind).accepts();
}

#[test]
fn kind_of_issuance_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let reissuance_kind = Some(IS_REISSUANCE);

    case::kind_of_issuance(reissuance.get_idx(), reissuance_kind).accepts();
}

#[test]
fn kind_of_issuance_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    let no_issuance_kind = None;

    // Inputs that issue nothing.
    case::kind_of_issuance(program.get_idx(), no_issuance_kind).accepts();
    case::kind_of_issuance(plain.get_idx(), no_issuance_kind).accepts();

    // Inputs that do not exist.
    case::kind_of_issuance(ReferenceTxInput::COUNT, no_issuance_kind).accepts();
    case::kind_of_issuance(MISSING, no_issuance_kind).accepts();
}

#[test]
fn kind_of_issuance_rejects_wrong_kind() {
    let issuance = ReferenceTxInput::Issuance;
    let reissuance = ReferenceTxInput::Reissuance;

    let new_issuance_kind = Some(NOT_REISSUANCE);
    let reissuance_kind = Some(IS_REISSUANCE);
    let no_issuance_kind = None;

    // A new issuance reported as a reissuance or as no issuance.
    case::kind_of_issuance(issuance.get_idx(), reissuance_kind).rejects(AssertFailed);
    case::kind_of_issuance(issuance.get_idx(), no_issuance_kind).rejects(AssertFailed);

    // A reissuance reported as a new issuance or as no issuance.
    case::kind_of_issuance(reissuance.get_idx(), new_issuance_kind).rejects(AssertFailed);
    case::kind_of_issuance(reissuance.get_idx(), no_issuance_kind).rejects(AssertFailed);
}

/// The test program unwraps the result to compare it against `Some`.
#[test]
fn kind_of_issuance_no_issuance_rejects_some() {
    let plain = ReferenceTxInput::Plain;

    let new_issuance_kind = Some(NOT_REISSUANCE);
    let reissuance_kind = Some(IS_REISSUANCE);

    // An input that issues nothing.
    case::kind_of_issuance(plain.get_idx(), new_issuance_kind).rejects(PrunedBranch);
    case::kind_of_issuance(plain.get_idx(), reissuance_kind).rejects(PrunedBranch);

    // An input that does not exist.
    case::kind_of_issuance(MISSING, new_issuance_kind).rejects(PrunedBranch);
    case::kind_of_issuance(MISSING, reissuance_kind).rejects(PrunedBranch);
}

// 1. is_issuance

#[test]
fn is_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    case::is_issuance(issuance.get_idx(), IS_ISSUANCE).accepts();

    // Issues the asset and reissuance tokens.
    case::is_issuance(issuance_with_token.get_idx(), IS_ISSUANCE).accepts();

    // Issues reissuance tokens only.
    case::is_issuance(token_only.get_idx(), IS_ISSUANCE).accepts();
}

#[test]
fn is_issuance_false() {
    let reissuance = ReferenceTxInput::Reissuance;
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // A reissuance is not a new issuance.
    case::is_issuance(reissuance.get_idx(), NOT_ISSUANCE).accepts();

    // Inputs that issue nothing.
    case::is_issuance(program.get_idx(), NOT_ISSUANCE).accepts();
    case::is_issuance(plain.get_idx(), NOT_ISSUANCE).accepts();

    // Inputs that do not exist.
    case::is_issuance(ReferenceTxInput::COUNT, NOT_ISSUANCE).accepts();
    case::is_issuance(MISSING, NOT_ISSUANCE).accepts();
}

#[test]
fn is_issuance_rejects_wrong_bool() {
    let issuance = ReferenceTxInput::Issuance;
    let reissuance = ReferenceTxInput::Reissuance;
    let plain = ReferenceTxInput::Plain;

    // A new issuance reported as not an issuance.
    case::is_issuance(issuance.get_idx(), NOT_ISSUANCE).rejects(AssertFailed);

    // A reissuance reported as a new issuance.
    case::is_issuance(reissuance.get_idx(), IS_ISSUANCE).rejects(AssertFailed);

    // An input that issues nothing, reported as a new issuance.
    case::is_issuance(plain.get_idx(), IS_ISSUANCE).rejects(AssertFailed);

    // An input that does not exist, reported as a new issuance.
    case::is_issuance(MISSING, IS_ISSUANCE).rejects(AssertFailed);
}

// 2. is_reissuance

#[test]
fn is_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::is_reissuance(reissuance.get_idx(), IS_REISSUANCE).accepts();
}

#[test]
fn is_reissuance_false() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // New issuances are not reissuances.
    case::is_reissuance(issuance.get_idx(), NOT_REISSUANCE).accepts();
    case::is_reissuance(issuance_with_token.get_idx(), NOT_REISSUANCE).accepts();
    case::is_reissuance(token_only.get_idx(), NOT_REISSUANCE).accepts();

    // Inputs that issue nothing.
    case::is_reissuance(program.get_idx(), NOT_REISSUANCE).accepts();
    case::is_reissuance(plain.get_idx(), NOT_REISSUANCE).accepts();

    // Inputs that do not exist.
    case::is_reissuance(ReferenceTxInput::COUNT, NOT_REISSUANCE).accepts();
    case::is_reissuance(MISSING, NOT_REISSUANCE).accepts();
}

#[test]
fn is_reissuance_rejects_wrong_bool() {
    let reissuance = ReferenceTxInput::Reissuance;
    let issuance = ReferenceTxInput::Issuance;
    let plain = ReferenceTxInput::Plain;

    // A reissuance reported as not a reissuance.
    case::is_reissuance(reissuance.get_idx(), NOT_REISSUANCE).rejects(AssertFailed);

    // A new issuance reported as a reissuance.
    case::is_reissuance(issuance.get_idx(), IS_REISSUANCE).rejects(AssertFailed);

    // An input that issues nothing, reported as a reissuance.
    case::is_reissuance(plain.get_idx(), IS_REISSUANCE).rejects(AssertFailed);

    // An input that does not exist, reported as a reissuance.
    case::is_reissuance(MISSING, IS_REISSUANCE).rejects(AssertFailed);
}

// 3. get_issuance_asset_id

#[test]
fn get_issuance_asset_id_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    let asset_id = reference_issuance(issuance).asset_id;
    case::get_issuance_asset_id(issuance.get_idx(), Some(asset_id)).accepts();

    // Issues the asset and reissuance tokens.
    let asset_id = reference_issuance(issuance_with_token).asset_id;
    case::get_issuance_asset_id(issuance_with_token.get_idx(), Some(asset_id)).accepts();

    // Issues reissuance tokens only: the asset ID exists all the same.
    let asset_id = reference_issuance(token_only).asset_id;
    case::get_issuance_asset_id(token_only.get_idx(), Some(asset_id)).accepts();
}

#[test]
fn get_issuance_asset_id_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let asset_id = reference_issuance(reissuance).asset_id;
    case::get_issuance_asset_id(reissuance.get_idx(), Some(asset_id)).accepts();
}

#[test]
fn get_issuance_asset_id_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_issuance_asset_id(program.get_idx(), None).accepts();
    case::get_issuance_asset_id(plain.get_idx(), None).accepts();

    // Inputs that do not exist.
    case::get_issuance_asset_id(ReferenceTxInput::COUNT, None).accepts();
    case::get_issuance_asset_id(MISSING, None).accepts();
}

#[test]
fn get_issuance_asset_id_rejects_wrong_asset() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let other_issuance = ReferenceTxInput::Issuance;

    let index = issuance_with_token.get_idx();

    // `None` for an input that issues something.
    case::get_issuance_asset_id(index, None).rejects(AssertFailed);

    // An arbitrary value.
    case::get_issuance_asset_id(index, Some(WRONG_U256)).rejects(AssertFailed);

    // The reissuance token of the same issuance.
    let token_id = reference_issuance(issuance_with_token).token_id;
    case::get_issuance_asset_id(index, Some(token_id)).rejects(AssertFailed);

    // The asset of another issuance.
    let other_asset_id = reference_issuance(other_issuance).asset_id;
    case::get_issuance_asset_id(index, Some(other_asset_id)).rejects(AssertFailed);
}

#[test]
fn get_issuance_asset_id_no_issuance_rejects_some() {
    let issuance = ReferenceTxInput::Issuance;
    let plain = ReferenceTxInput::Plain;

    let asset_id = reference_issuance(issuance).asset_id;

    // An input that issues nothing.
    case::get_issuance_asset_id(plain.get_idx(), Some(asset_id)).rejects(PrunedBranch);

    // An input that does not exist.
    case::get_issuance_asset_id(MISSING, Some(asset_id)).rejects(PrunedBranch);
}

// 4. get_reissuance_token

#[test]
fn get_reissuance_token_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only: the token ID exists all the same.
    let token_id = reference_issuance(issuance).token_id;
    case::get_reissuance_token(issuance.get_idx(), Some(token_id)).accepts();

    // Issues the asset and reissuance tokens.
    let token_id = reference_issuance(issuance_with_token).token_id;
    case::get_reissuance_token(issuance_with_token.get_idx(), Some(token_id)).accepts();

    // Issues reissuance tokens only.
    let token_id = reference_issuance(token_only).token_id;
    case::get_reissuance_token(token_only.get_idx(), Some(token_id)).accepts();
}

#[test]
fn get_reissuance_token_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let token_id = reference_issuance(reissuance).token_id;
    case::get_reissuance_token(reissuance.get_idx(), Some(token_id)).accepts();
}

#[test]
fn get_reissuance_token_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_reissuance_token(program.get_idx(), None).accepts();
    case::get_reissuance_token(plain.get_idx(), None).accepts();

    // Inputs that do not exist.
    case::get_reissuance_token(ReferenceTxInput::COUNT, None).accepts();
    case::get_reissuance_token(MISSING, None).accepts();
}

#[test]
fn get_reissuance_token_rejects_wrong_token() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let other_issuance = ReferenceTxInput::TokenOnly;

    let index = issuance_with_token.get_idx();

    // `None` for an input that issues something.
    case::get_reissuance_token(index, None).rejects(AssertFailed);

    // An arbitrary value.
    case::get_reissuance_token(index, Some(WRONG_U256)).rejects(AssertFailed);

    // The asset of the same issuance.
    let asset_id = reference_issuance(issuance_with_token).asset_id;
    case::get_reissuance_token(index, Some(asset_id)).rejects(AssertFailed);

    // The reissuance token of another issuance.
    let other_token_id = reference_issuance(other_issuance).token_id;
    case::get_reissuance_token(index, Some(other_token_id)).rejects(AssertFailed);
}

#[test]
fn get_reissuance_token_no_issuance_rejects_some() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let plain = ReferenceTxInput::Plain;

    let token_id = reference_issuance(issuance_with_token).token_id;

    // An input that issues nothing.
    case::get_reissuance_token(plain.get_idx(), Some(token_id)).rejects(PrunedBranch);

    // An input that does not exist.
    case::get_reissuance_token(MISSING, Some(token_id)).rejects(PrunedBranch);
}

// 5. get_issuance_entropy

/// A new issuance derives its entropy from the outpoint it spends and its contract hash.
#[test]
fn get_issuance_entropy_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    let entropy = reference_issuance(issuance).entropy;
    case::get_issuance_entropy(issuance.get_idx(), Some(entropy)).accepts();

    // Issues the asset and reissuance tokens.
    let entropy = reference_issuance(issuance_with_token).entropy;
    case::get_issuance_entropy(issuance_with_token.get_idx(), Some(entropy)).accepts();

    // Issues reissuance tokens only.
    let entropy = reference_issuance(token_only).entropy;
    case::get_issuance_entropy(token_only.get_idx(), Some(entropy)).accepts();
}

/// A reissuance carries the entropy of the original issuance as it is.
#[test]
fn get_issuance_entropy_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    let entropy = reference_issuance(reissuance).entropy;
    case::get_issuance_entropy(reissuance.get_idx(), Some(entropy)).accepts();
}

#[test]
fn get_issuance_entropy_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_issuance_entropy(program.get_idx(), None).accepts();
    case::get_issuance_entropy(plain.get_idx(), None).accepts();

    // Inputs that do not exist.
    case::get_issuance_entropy(ReferenceTxInput::COUNT, None).accepts();
    case::get_issuance_entropy(MISSING, None).accepts();
}

#[test]
fn get_issuance_entropy_rejects_wrong_entropy() {
    let issuance = ReferenceTxInput::Issuance;
    let other_issuance = ReferenceTxInput::IssuanceWithToken;

    let index = issuance.get_idx();

    // `None` for an input that issues something.
    case::get_issuance_entropy(index, None).rejects(AssertFailed);

    // An arbitrary value.
    case::get_issuance_entropy(index, Some(WRONG_U256)).rejects(AssertFailed);

    // The asset derived from that entropy.
    let asset_id = reference_issuance(issuance).asset_id;
    case::get_issuance_entropy(index, Some(asset_id)).rejects(AssertFailed);

    // The entropy of another issuance.
    let other_entropy = reference_issuance(other_issuance).entropy;
    case::get_issuance_entropy(index, Some(other_entropy)).rejects(AssertFailed);
}

#[test]
fn get_issuance_entropy_no_issuance_rejects_some() {
    let issuance = ReferenceTxInput::Issuance;
    let plain = ReferenceTxInput::Plain;

    let entropy = reference_issuance(issuance).entropy;

    // An input that issues nothing.
    case::get_issuance_entropy(plain.get_idx(), Some(entropy)).rejects(PrunedBranch);

    // An input that does not exist.
    case::get_issuance_entropy(MISSING, Some(entropy)).rejects(PrunedBranch);
}

// 6. get_issuance_asset_amount

#[test]
fn get_issuance_asset_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;

    // Issues the asset only.
    case::get_issuance_asset_amount(issuance.get_idx(), Some(explicit_amount1(ISSUANCE_AMOUNT)))
        .accepts();

    // Issues the asset and reissuance tokens.
    case::get_issuance_asset_amount(
        issuance_with_token.get_idx(),
        Some(explicit_amount1(ISSUANCE_AMOUNT)),
    )
    .accepts();
}

/// An issuance of reissuance tokens only issues an explicit zero of the asset.
#[test]
fn get_issuance_asset_amount_token_only() {
    let token_only = ReferenceTxInput::TokenOnly;

    case::get_issuance_asset_amount(token_only.get_idx(), Some(explicit_amount1(0))).accepts();
}

#[test]
fn get_issuance_asset_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::get_issuance_asset_amount(
        reissuance.get_idx(),
        Some(explicit_amount1(REISSUANCE_AMOUNT)),
    )
    .accepts();
}

#[test]
fn get_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_issuance_asset_amount(program.get_idx(), None).accepts();
    case::get_issuance_asset_amount(plain.get_idx(), None).accepts();

    // Inputs that do not exist.
    case::get_issuance_asset_amount(ReferenceTxInput::COUNT, None).accepts();
    case::get_issuance_asset_amount(MISSING, None).accepts();
}

#[test]
fn get_issuance_asset_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let plain = ReferenceTxInput::Plain;

    let index = issuance_with_token.get_idx();

    // `None` for an input that issues something.
    case::get_issuance_asset_amount(index, None).rejects(AssertFailed);

    // One more than issued.
    case::get_issuance_asset_amount(index, Some(explicit_amount1(ISSUANCE_AMOUNT + 1)))
        .rejects(AssertFailed);

    // The reissuance tokens issued alongside.
    case::get_issuance_asset_amount(index, Some(explicit_amount1(TOKEN_AMOUNT)))
        .rejects(AssertFailed);

    // A confidential amount for an explicit one.
    case::get_issuance_asset_amount(index, Some(confidential_amount1(WRONG_CONFIDENTIAL)))
        .rejects(AssertFailed);

    // An amount for an input that issues nothing.
    case::get_issuance_asset_amount(plain.get_idx(), Some(explicit_amount1(0)))
        .rejects(PrunedBranch);
}

// 7. get_confidential_issuance_asset_amount

// Simplex only builds explicit issuance amounts, so every input fails before comparing.
#[test]
fn get_confidential_issuance_asset_amount_explicit_amount() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let reissuance = ReferenceTxInput::Reissuance;

    // New issuances.
    case::get_confidential_issuance_asset_amount(issuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_issuance_asset_amount(issuance_with_token.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_issuance_asset_amount(token_only.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // A reissuance.
    case::get_confidential_issuance_asset_amount(reissuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

#[test]
fn get_confidential_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_confidential_issuance_asset_amount(program.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_issuance_asset_amount(plain.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // Inputs that do not exist.
    case::get_confidential_issuance_asset_amount(ReferenceTxInput::COUNT, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_issuance_asset_amount(MISSING, WRONG_CONFIDENTIAL).rejects(PrunedBranch);
}

// 8. get_explicit_issuance_asset_amount

#[test]
fn get_explicit_issuance_asset_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only.
    case::get_explicit_issuance_asset_amount(issuance.get_idx(), ISSUANCE_AMOUNT).accepts();

    // Issues the asset and reissuance tokens.
    case::get_explicit_issuance_asset_amount(issuance_with_token.get_idx(), ISSUANCE_AMOUNT)
        .accepts();

    // Issues reissuance tokens only: an explicit zero of the asset.
    case::get_explicit_issuance_asset_amount(token_only.get_idx(), 0).accepts();
}

#[test]
fn get_explicit_issuance_asset_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::get_explicit_issuance_asset_amount(reissuance.get_idx(), REISSUANCE_AMOUNT).accepts();
}

#[test]
fn get_explicit_issuance_asset_amount_rejects_wrong_amount() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let reissuance = ReferenceTxInput::Reissuance;

    // One more than issued.
    case::get_explicit_issuance_asset_amount(issuance.get_idx(), ISSUANCE_AMOUNT + 1)
        .rejects(AssertFailed);

    // The reissuance tokens issued alongside.
    case::get_explicit_issuance_asset_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT)
        .rejects(AssertFailed);

    // The amount of a new issuance, for a reissuance.
    case::get_explicit_issuance_asset_amount(reissuance.get_idx(), ISSUANCE_AMOUNT)
        .rejects(AssertFailed);
}

#[test]
fn get_explicit_issuance_asset_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_explicit_issuance_asset_amount(program.get_idx(), 0).rejects(PrunedBranch);
    case::get_explicit_issuance_asset_amount(plain.get_idx(), 0).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::get_explicit_issuance_asset_amount(ReferenceTxInput::COUNT, 0).rejects(PrunedBranch);
    case::get_explicit_issuance_asset_amount(MISSING, 0).rejects(PrunedBranch);
}

// 9. get_reissuance_token_amount

#[test]
fn get_reissuance_token_amount_new_issuance() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset and reissuance tokens.
    case::get_reissuance_token_amount(
        issuance_with_token.get_idx(),
        Some(explicit_amount1(TOKEN_AMOUNT)),
    )
    .accepts();

    // Issues reissuance tokens only.
    case::get_reissuance_token_amount(token_only.get_idx(), Some(explicit_amount1(TOKEN_AMOUNT)))
        .accepts();
}

/// A new issuance without reissuance tokens issues an explicit zero of them.
#[test]
fn get_reissuance_token_amount_without_token() {
    let issuance = ReferenceTxInput::Issuance;

    case::get_reissuance_token_amount(issuance.get_idx(), Some(explicit_amount1(0))).accepts();
}

/// A reissuance issues no reissuance tokens.
#[test]
fn get_reissuance_token_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::get_reissuance_token_amount(reissuance.get_idx(), Some(explicit_amount1(0))).accepts();
}

#[test]
fn get_reissuance_token_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_reissuance_token_amount(program.get_idx(), None).accepts();
    case::get_reissuance_token_amount(plain.get_idx(), None).accepts();

    // Inputs that do not exist.
    case::get_reissuance_token_amount(ReferenceTxInput::COUNT, None).accepts();
    case::get_reissuance_token_amount(MISSING, None).accepts();
}

#[test]
fn get_reissuance_token_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let plain = ReferenceTxInput::Plain;

    let index = issuance_with_token.get_idx();

    // `None` for an input that issues something.
    case::get_reissuance_token_amount(index, None).rejects(AssertFailed);

    // One more than issued.
    case::get_reissuance_token_amount(index, Some(explicit_amount1(TOKEN_AMOUNT + 1)))
        .rejects(AssertFailed);

    // The asset issued alongside.
    case::get_reissuance_token_amount(index, Some(explicit_amount1(ISSUANCE_AMOUNT)))
        .rejects(AssertFailed);

    // A confidential amount for an explicit one.
    case::get_reissuance_token_amount(index, Some(confidential_amount1(WRONG_CONFIDENTIAL)))
        .rejects(AssertFailed);

    // An amount for an input that issues nothing.
    case::get_reissuance_token_amount(plain.get_idx(), Some(explicit_amount1(0)))
        .rejects(PrunedBranch);
}

// 10. get_confidential_reissuance_token_amount

// Simplex only builds explicit issuance amounts, so every input fails before comparing.
#[test]
fn get_confidential_reissuance_token_amount_explicit_amount() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;
    let reissuance = ReferenceTxInput::Reissuance;

    // New issuances.
    case::get_confidential_reissuance_token_amount(issuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_reissuance_token_amount(
        issuance_with_token.get_idx(),
        WRONG_CONFIDENTIAL,
    )
    .rejects(PrunedBranch);
    case::get_confidential_reissuance_token_amount(token_only.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // A reissuance.
    case::get_confidential_reissuance_token_amount(reissuance.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

#[test]
fn get_confidential_reissuance_token_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_confidential_reissuance_token_amount(program.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_reissuance_token_amount(plain.get_idx(), WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);

    // Inputs that do not exist.
    case::get_confidential_reissuance_token_amount(ReferenceTxInput::COUNT, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
    case::get_confidential_reissuance_token_amount(MISSING, WRONG_CONFIDENTIAL)
        .rejects(PrunedBranch);
}

// 11. get_explicit_reissuance_token_amount

#[test]
fn get_explicit_reissuance_token_amount_new_issuance() {
    let issuance = ReferenceTxInput::Issuance;
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let token_only = ReferenceTxInput::TokenOnly;

    // Issues the asset only: an explicit zero of reissuance tokens.
    case::get_explicit_reissuance_token_amount(issuance.get_idx(), 0).accepts();

    // Issues the asset and reissuance tokens.
    case::get_explicit_reissuance_token_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT)
        .accepts();

    // Issues reissuance tokens only.
    case::get_explicit_reissuance_token_amount(token_only.get_idx(), TOKEN_AMOUNT).accepts();
}

/// A reissuance issues no reissuance tokens.
#[test]
fn get_explicit_reissuance_token_amount_reissuance() {
    let reissuance = ReferenceTxInput::Reissuance;

    case::get_explicit_reissuance_token_amount(reissuance.get_idx(), 0).accepts();
}

#[test]
fn get_explicit_reissuance_token_amount_rejects_wrong_amount() {
    let issuance_with_token = ReferenceTxInput::IssuanceWithToken;
    let reissuance = ReferenceTxInput::Reissuance;

    // One more than issued.
    case::get_explicit_reissuance_token_amount(issuance_with_token.get_idx(), TOKEN_AMOUNT + 1)
        .rejects(AssertFailed);

    // The asset issued alongside.
    case::get_explicit_reissuance_token_amount(issuance_with_token.get_idx(), ISSUANCE_AMOUNT)
        .rejects(AssertFailed);

    // Reissuance tokens for a reissuance, which issues none.
    case::get_explicit_reissuance_token_amount(reissuance.get_idx(), TOKEN_AMOUNT)
        .rejects(AssertFailed);
}

#[test]
fn get_explicit_reissuance_token_amount_no_issuance() {
    let program = ReferenceTxInput::Program;
    let plain = ReferenceTxInput::Plain;

    // Inputs that issue nothing.
    case::get_explicit_reissuance_token_amount(program.get_idx(), 0).rejects(PrunedBranch);
    case::get_explicit_reissuance_token_amount(plain.get_idx(), 0).rejects(PrunedBranch);

    // Inputs that do not exist.
    case::get_explicit_reissuance_token_amount(ReferenceTxInput::COUNT, 0).rejects(PrunedBranch);
    case::get_explicit_reissuance_token_amount(MISSING, 0).rejects(PrunedBranch);
}
