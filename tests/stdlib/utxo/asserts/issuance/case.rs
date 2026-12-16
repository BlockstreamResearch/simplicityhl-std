use simplex::either::Either;
use simplex::transaction::FinalTransaction;

use simplicityhl_std::artifacts::tests::utxo::asserts::issuance::IssuanceProgram as IssuanceTestProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::issuance::derived_issuance::{
    IssuanceArguments as IssuanceTestArguments, IssuanceWitness as IssuanceTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::confidential::{Amount1, Confidential1};
use crate::common::issuance_utils::issuance_reference_tx;

pub const PROGRAM_NAME: &str = "utxo::asserts::issuance";

#[derive(Clone, Copy)]
pub enum FunctionToTest {
    KindOfIssuance = 0,
    Issuance = 1,
    Reissuance = 2,
    IssuanceAssetId = 3,
    ReissuanceToken = 4,
    IssuanceEntropy = 5,
    IssuanceAssetAmount = 6,
    // Currently, the happy path for the confidential amount of issuance or reissuance cannot be tested due to simplex limitations
    ConfidentialIssuanceAssetAmount = 7,
    ExplicitIssuanceAssetAmount = 8,
    ReissuanceTokenAmount = 9,
    // Currently, the happy path for the confidential amount of issuance cannot be tested due to simplex limitations
    ConfidentialReissuanceTokenAmount = 10,
    ExplicitReissuanceTokenAmount = 11,
}

pub fn assert_kind_of_issuance(index: u32, expected: Option<bool>) -> Case {
    Case::new(FunctionToTest::KindOfIssuance)
        .at(index)
        .expected_kind(expected)
}

pub fn assert_issuance(index: u32) -> Case {
    Case::new(FunctionToTest::Issuance).at(index)
}

pub fn assert_reissuance(index: u32) -> Case {
    Case::new(FunctionToTest::Reissuance).at(index)
}

pub fn assert_issuance_asset_id(index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::IssuanceAssetId)
        .at(index)
        .expected_u256(expected)
}

pub fn assert_reissuance_token(index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::ReissuanceToken)
        .at(index)
        .expected_u256(expected)
}

pub fn assert_issuance_entropy(index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::IssuanceEntropy)
        .at(index)
        .expected_u256(expected)
}

pub fn assert_issuance_asset_amount(index: u32, expected: Amount1) -> Case {
    Case::new(FunctionToTest::IssuanceAssetAmount)
        .expected_amount(expected)
        .at(index)
}

pub fn assert_confidential_issuance_asset_amount(index: u32, expected: Confidential1) -> Case {
    Case::new(FunctionToTest::ConfidentialIssuanceAssetAmount)
        .expected_confidential_amount(expected)
        .at(index)
}

pub fn assert_explicit_issuance_asset_amount(index: u32, expected: u64) -> Case {
    Case::new(FunctionToTest::ExplicitIssuanceAssetAmount)
        .at(index)
        .expected_explicit_amount(expected)
}

pub fn assert_reissuance_token_amount(index: u32, expected: Amount1) -> Case {
    Case::new(FunctionToTest::ReissuanceTokenAmount)
        .expected_amount(expected)
        .at(index)
}

pub fn assert_confidential_reissuance_token_amount(index: u32, expected: Confidential1) -> Case {
    Case::new(FunctionToTest::ConfidentialReissuanceTokenAmount)
        .expected_confidential_amount(expected)
        .at(index)
}

pub fn assert_explicit_reissuance_token_amount(index: u32, expected: u64) -> Case {
    Case::new(FunctionToTest::ExplicitReissuanceTokenAmount)
        .at(index)
        .expected_explicit_amount(expected)
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: IssuanceTestWitness,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: IssuanceTestWitness {
                function_index: function as u8,
                input_index: 0,
                expected_kind: None,
                expected_u256: [0; 32],
                expected_amount: Either::Right(0),
                expected_confidential_amount: (0, [0; 32]),
                expected_explicit_amount: 0,
            },
        }
    }

    /// The input or output the function reads. The input- and output-only functions ignore
    /// `is_input_index`, so it is set to match them.
    fn at(mut self, index: u32) -> Self {
        self.witness.input_index = index;
        self
    }

    fn expected_kind(mut self, expected: Option<bool>) -> Self {
        self.witness.expected_kind = expected;
        self
    }

    fn expected_u256(mut self, expected: [u8; 32]) -> Self {
        self.witness.expected_u256 = expected;
        self
    }

    fn expected_amount(mut self, expected: Amount1) -> Self {
        self.witness.expected_amount = expected;
        self
    }

    fn expected_confidential_amount(mut self, expected: Confidential1) -> Self {
        self.witness.expected_confidential_amount = expected;
        self
    }

    fn expected_explicit_amount(mut self, expected: u64) -> Self {
        self.witness.expected_explicit_amount = expected;
        self
    }
}

impl DispatchCase for Case {
    type Program = IssuanceTestProgram;

    const PROGRAM_NAME: &'static str = PROGRAM_NAME;

    fn arguments() -> IssuanceTestArguments {
        IssuanceTestArguments {}
    }

    fn into_witness(self) -> IssuanceTestWitness {
        self.witness
    }

    fn transaction(&self) -> Option<FinalTransaction> {
        Some(issuance_reference_tx())
    }
}
