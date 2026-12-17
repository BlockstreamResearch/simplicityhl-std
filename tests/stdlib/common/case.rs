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

    fn program() -> Program {
        let arguments: Arguments = Self::arguments().into();

        Self::Program::build_program(&arguments)
            .unwrap_or_else(|error| panic!("{} does not compile: {error}", Self::PROGRAM_NAME))
    }

    fn configure_storage(&self, program: Program) -> Program {
        program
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
        let program = self.configure_storage(Self::program());

        unit::check_in(&program, self.into_witness(), tx, expect);
    }
}
