use simplex::simplicityhl::elements::TxOut;

use simplicityhl_std::artifacts::tests::utxo::asserts::amount::AmountProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::amount::derived_amount::{
    AmountArguments, AmountWitness,
};

use crate::common::confidential::{Confidential1, decode_point};
use crate::utxo::asserts::blindable::case::{Blindable, FunctionToTest};
use crate::utxo::asserts::tx_utils::{IndexType, Repr};

pub enum Amount {}

impl Blindable for Amount {
    type Program = AmountProgram;
    type Explicit = u64;
    type Confidential = Confidential1;

    const PROGRAM_NAME: &'static str = "utxo::asserts::amount";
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
        txout.value.explicit().expect("an explicit amount")
    }

    fn confidential(txout: &TxOut) -> Confidential1 {
        let commitment = txout.value.commitment().expect("a confidential amount");

        decode_point(commitment.serialize())
    }
}
