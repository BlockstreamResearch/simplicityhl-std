use simplex::elements::FinalTransaction;

use simplicityhl_std::artifacts::tests::utxo::getters::issuance::IssuanceProgram as IssuanceTestProgram;
use simplicityhl_std::artifacts::tests::utxo::getters::issuance::derived_issuance::{
    IssuanceArguments as IssuanceTestArguments, IssuanceWitness as IssuanceTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::confidential::{Amount1, Confidential1, TokenAmount1};
use crate::utxo::getters::issuance::issuance_utils::issuance_reference_tx;

pub const PROGRAM_NAME: &str = "utxo::getters::issuance";

#[derive(Clone, Copy)]
pub enum FunctionToTest {
    KindOfIssuance = 0,
    IsIssuance = 1,
    IsReissuance = 2,
    GetIssuanceAssetId = 3,
    GetReissuanceToken = 4,
    GetIssuanceEntropy = 5,
    GetIssuanceAssetAmount = 6,
    GetConfidentialIssuanceAssetAmount = 7,
    GetExplicitIssuanceAssetAmount = 8,
    GetReissuanceTokenAmount = 9,
    GetConfidentialReissuanceTokenAmount = 10,
    GetExplicitReissuanceTokenAmount = 11,
}

pub fn kind_of_issuance(index: u32, expected: Option<bool>) -> Case {
    Case::new(FunctionToTest::KindOfIssuance, index).expect_kind(expected)
}

pub fn is_issuance(index: u32, expected: bool) -> Case {
    Case::new(FunctionToTest::IsIssuance, index).expect_bool(expected)
}

pub fn is_reissuance(index: u32, expected: bool) -> Case {
    Case::new(FunctionToTest::IsReissuance, index).expect_bool(expected)
}

pub fn get_issuance_asset_id(index: u32, expected: Option<[u8; 32]>) -> Case {
    Case::new(FunctionToTest::GetIssuanceAssetId, index).expect_u256(expected)
}

pub fn get_reissuance_token(index: u32, expected: Option<[u8; 32]>) -> Case {
    Case::new(FunctionToTest::GetReissuanceToken, index).expect_u256(expected)
}

pub fn get_issuance_entropy(index: u32, expected: Option<[u8; 32]>) -> Case {
    Case::new(FunctionToTest::GetIssuanceEntropy, index).expect_u256(expected)
}

pub fn get_issuance_asset_amount(index: u32, expected: Option<Amount1>) -> Case {
    Case::new(FunctionToTest::GetIssuanceAssetAmount, index).expect_amount(expected)
}

pub fn get_confidential_issuance_asset_amount(index: u32, expected: Confidential1) -> Case {
    Case::new(FunctionToTest::GetConfidentialIssuanceAssetAmount, index)
        .expect_confidential(expected)
}

pub fn get_explicit_issuance_asset_amount(index: u32, expected: u64) -> Case {
    Case::new(FunctionToTest::GetExplicitIssuanceAssetAmount, index).expect_explicit(expected)
}

pub fn get_reissuance_token_amount(index: u32, expected: Option<TokenAmount1>) -> Case {
    Case::new(FunctionToTest::GetReissuanceTokenAmount, index).expect_amount(expected)
}

pub fn get_confidential_reissuance_token_amount(index: u32, expected: Confidential1) -> Case {
    Case::new(FunctionToTest::GetConfidentialReissuanceTokenAmount, index)
        .expect_confidential(expected)
}

pub fn get_explicit_reissuance_token_amount(index: u32, expected: u64) -> Case {
    Case::new(FunctionToTest::GetExplicitReissuanceTokenAmount, index).expect_explicit(expected)
}

/// A case runs in [`issuance_reference_tx`].
#[derive(Clone, Debug)]
pub struct Case {
    witness: IssuanceTestWitness,
}

impl Case {
    fn new(function: FunctionToTest, index: u32) -> Self {
        Self {
            witness: IssuanceTestWitness {
                function_index: function as u8,
                input_index: index,
                expected_kind: None,
                expected_bool: false,
                expected_u256: None,
                expected_amount: None,
                expected_confidential_amount: (0, [0; 32]),
                expected_explicit_amount: 0,
            },
        }
    }

    fn expect_kind(mut self, expected: Option<bool>) -> Self {
        self.witness.expected_kind = expected;
        self
    }

    fn expect_bool(mut self, expected: bool) -> Self {
        self.witness.expected_bool = expected;
        self
    }

    fn expect_u256(mut self, expected: Option<[u8; 32]>) -> Self {
        self.witness.expected_u256 = expected;
        self
    }

    fn expect_amount(mut self, expected: Option<Amount1>) -> Self {
        self.witness.expected_amount = expected;
        self
    }

    fn expect_confidential(mut self, expected: Confidential1) -> Self {
        self.witness.expected_confidential_amount = expected;
        self
    }

    fn expect_explicit(mut self, expected: u64) -> Self {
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

    fn program() -> IssuanceTestProgram {
        IssuanceTestProgram::new(Self::arguments())
    }

    fn into_witness(self) -> IssuanceTestWitness {
        self.witness
    }

    fn transaction(&self) -> Option<FinalTransaction> {
        Some(issuance_reference_tx())
    }
}
