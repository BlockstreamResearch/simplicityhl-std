use simplex::elements::FinalTransaction;

use simplicityhl_std::artifacts::tests::utxo::asserts::script_hash::ScriptHashProgram as ScriptHashTestProgram;
use simplicityhl_std::artifacts::tests::utxo::asserts::script_hash::derived_script_hash::{
    ScriptHashArguments as ScriptHashTestArguments, ScriptHashWitness as ScriptHashTestWitness,
};

use crate::common::case::DispatchCase;
use crate::utxo::tx_utils::IndexType;

pub const PROGRAM_NAME: &str = "utxo::asserts::script_hash";

#[derive(Clone, Copy)]
pub enum FunctionToTest {
    Script = 0,
    InputScript = 1,
    OutputScript = 2,
}

pub fn assert_script_hash(index_type: IndexType, index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::Script)
        .at(index_type, index)
        .expect(expected)
}

pub fn assert_input_script_hash(index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::InputScript)
        .at(IndexType::Input, index)
        .expect(expected)
}

pub fn assert_output_script_hash(index: u32, expected: [u8; 32]) -> Case {
    Case::new(FunctionToTest::OutputScript)
        .at(IndexType::Output, index)
        .expect(expected)
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: ScriptHashTestWitness,
    tx: Option<FinalTransaction>,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: ScriptHashTestWitness {
                function_index: function as u8,
                index: 0,
                is_input_index: false,
                expected: [0; 32],
            },
            tx: None,
        }
    }

    /// Runs the case in `tx`.
    pub fn in_tx(mut self, tx: FinalTransaction) -> Self {
        self.tx = Some(tx);
        self
    }

    /// The input or output the function reads. The input- and output-only functions ignore
    /// `is_input_index`, so it is set to match them.
    fn at(mut self, index_type: IndexType, index: u32) -> Self {
        self.witness.is_input_index = index_type.is_input();
        self.witness.index = index;
        self
    }

    fn expect(mut self, expected: [u8; 32]) -> Self {
        self.witness.expected = expected;
        self
    }
}

impl DispatchCase for Case {
    type Program = ScriptHashTestProgram;

    const PROGRAM_NAME: &'static str = PROGRAM_NAME;

    fn arguments() -> ScriptHashTestArguments {
        ScriptHashTestArguments {}
    }

    fn into_witness(self) -> ScriptHashTestWitness {
        self.witness
    }

    fn program() -> ScriptHashTestProgram {
        ScriptHashTestProgram::new(Self::arguments())
    }

    fn transaction(&self) -> Option<FinalTransaction> {
        self.tx.clone()
    }
}
