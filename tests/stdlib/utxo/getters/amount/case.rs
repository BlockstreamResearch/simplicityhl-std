use simplex::simplicityhl::elements::TxOut;

use simplicityhl_std::artifacts::tests::utxo::getters::amount::AmountProgram;
use simplicityhl_std::artifacts::tests::utxo::getters::amount::derived_amount::{
    AmountArguments, AmountWitness,
};

use crate::common::confidential::Confidential1;
use crate::utxo::blindable::case::{Blindable, FunctionToTest};
use crate::utxo::tx_utils::{IndexType, Repr, confidential_amount, explicit_amount};

pub enum Amount {}

impl Blindable for Amount {
    type Program = AmountProgram;
    type Explicit = u64;
    type Confidential = Confidential1;

    const PROGRAM_NAME: &'static str = "utxo::getters::amount";
    const EXPLICIT: &'static [Repr] = &[Repr::Explicit, Repr::ConfidentialAsset];
    const CONFIDENTIAL: &'static [Repr] = &[Repr::Confidential, Repr::ConfidentialAmount];

    fn arguments() -> AmountArguments {
        AmountArguments {}
    }

    fn witness(function: FunctionToTest, index_type: IndexType, index: u32) -> AmountWitness {
        AmountWitness {
            function_index: function as u8,
            index,
            is_input_index: index_type.is_input(),
            expected: 0,
            expected_parity: 0,
            expected_conf: [0; 32],
        }
    }

    fn function_index(witness: &AmountWitness) -> u8 {
        witness.function_index
    }

    fn position(witness: &mut AmountWitness) -> (IndexType, &mut u32) {
        (
            IndexType::from_is_input(witness.is_input_index),
            &mut witness.index,
        )
    }

    fn set_explicit(witness: &mut AmountWitness, expected: u64) {
        witness.expected = expected;
    }

    fn set_confidential(witness: &mut AmountWitness, (parity, x): Confidential1) {
        witness.expected_parity = parity;
        witness.expected_conf = x;
    }

    fn explicit(txout: &TxOut) -> u64 {
        explicit_amount(txout)
    }

    fn confidential(txout: &TxOut) -> Confidential1 {
        confidential_amount(txout)
    }
}
