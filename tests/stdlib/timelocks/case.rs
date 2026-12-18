use simplex::elements::FinalTransaction;

use simplicityhl_std::artifacts::tests::timelocks::TimelocksProgram as TimelocksTestProgram;
use simplicityhl_std::artifacts::tests::timelocks::derived_timelocks::{
    TimelocksArguments as TimelocksTestArguments, TimelocksWitness as TimelocksTestWitness,
};

use crate::common::case::DispatchCase;
use crate::common::unit::UnitTx;

pub const PROGRAM_NAME: &str = "timelocks";

#[derive(Clone, Copy)]
pub enum FunctionToTest {
    EnforceRelativeDistance = 0,
    EnforceRelativeDuration = 1,
}

pub fn enforce_relative_distance(min_distance: u16) -> Case {
    Case::new(FunctionToTest::EnforceRelativeDistance).min_distance(min_distance)
}

pub fn enforce_relative_duration(min_duration: u16) -> Case {
    Case::new(FunctionToTest::EnforceRelativeDuration).min_duration(min_duration)
}

#[derive(Clone, Debug)]
pub struct Case {
    witness: TimelocksTestWitness,
    tx: Option<FinalTransaction>,
    version: Option<u32>,
}

impl Case {
    fn new(function: FunctionToTest) -> Self {
        Self {
            witness: TimelocksTestWitness {
                function_index: function as u8,
                min_distance: 0,
                min_duration: 0,
            },
            tx: None,
            version: None,
        }
    }

    /// Runs the case in `tx`.
    pub fn in_tx(mut self, tx: FinalTransaction) -> Self {
        self.tx = Some(tx);
        self
    }

    /// Runs the case as a transaction of `version`.
    pub fn in_version(mut self, version: u32) -> Self {
        self.version = Some(version);
        self
    }

    fn min_distance(mut self, min_distance: u16) -> Self {
        self.witness.min_distance = min_distance;
        self
    }

    fn min_duration(mut self, min_duration: u16) -> Self {
        self.witness.min_duration = min_duration;
        self
    }
}

impl DispatchCase for Case {
    type Program = TimelocksTestProgram;

    const PROGRAM_NAME: &'static str = PROGRAM_NAME;

    fn arguments() -> TimelocksTestArguments {
        TimelocksTestArguments {}
    }

    fn into_witness(self) -> TimelocksTestWitness {
        self.witness
    }

    fn program() -> TimelocksTestProgram {
        TimelocksTestProgram::new(Self::arguments())
    }

    fn transaction(&self) -> Option<FinalTransaction> {
        self.tx.clone()
    }

    fn unit_tx(&self) -> UnitTx {
        let tx = UnitTx::from(self.transaction());

        match self.version {
            Some(version) => tx.with_version(version),
            None => tx,
        }
    }
}
