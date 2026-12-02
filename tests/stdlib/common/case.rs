use std::fmt::Debug;

use simplex::fuzz::FuzzProgramTrait;
use simplex::program::{Program, ProgramSchema};
use simplex::simplicityhl::Arguments;
use simplex::transaction::FinalTransaction;

use crate::common::core::Expect;
use crate::common::uint::TestUint;
use crate::common::unit::{self, UnitTx};

pub trait DispatchCase: Sized + 'static {
    type Program: FuzzProgramTrait;

    const PROGRAM_NAME: &'static str = "program";

    fn arguments() -> <Self::Program as ProgramSchema>::Arguments;

    fn into_witness(self) -> <Self::Program as ProgramSchema>::Witness;

    fn transaction(&self) -> Option<FinalTransaction> {
        None
    }

    fn program() -> Program {
        let arguments: Arguments = Self::arguments().into();

        Self::Program::build_program(&arguments)
            .unwrap_or_else(|error| panic!("{} does not compile: {error}", Self::PROGRAM_NAME))
    }

    #[track_caller]
    fn accepts(self) {
        self.check(Expect::Ok);
    }

    #[track_caller]
    fn rejects(self, reason: Expect) {
        assert_ne!(
            reason,
            Expect::Ok,
            "use `accepts` for cases that must succeed"
        );

        self.check(reason);
    }

    #[track_caller]
    fn check(self, expect: Expect) {
        let tx: UnitTx = self.transaction();

        unit::check_in(&Self::program(), self.into_witness(), tx, expect);
    }
}

/// Dispatches correct creation of a `Case` with input params.
pub trait MathCase: DispatchCase + Debug {
    type Uint: TestUint;

    /// Builds the case for `op(a, b)` checked against `expected`.
    fn new(op: u8, a: Self::Uint, b: Self::Uint, expected: Option<Self::Uint>) -> Self;
}
