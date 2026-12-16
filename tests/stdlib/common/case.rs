use simplex::fuzz::FuzzProgramTrait;
use simplex::program::{Program, ProgramSchema};
use simplex::simplicityhl::Arguments;
use simplex::transaction::FinalTransaction;

use crate::common::core::Expect;
use crate::common::unit::{self, UnitTx};

pub trait DispatchCase: Sized + 'static {
    type Program: FuzzProgramTrait;

    const PROGRAM_NAME: &'static str = "program";

    fn arguments() -> <Self::Program as ProgramSchema>::Arguments;

    fn into_witness(self) -> <Self::Program as ProgramSchema>::Witness;

    fn transaction(&self) -> Option<FinalTransaction> {
        None
    }

    /// Used for cases when the `Case` can't express needed transaction with `FinalTransaction` API.
    fn unit_tx(&self) -> UnitTx {
        self.transaction().into()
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
        let tx = self.unit_tx();

        unit::check_in(&Self::program(), self.into_witness(), tx, expect);
    }
}
