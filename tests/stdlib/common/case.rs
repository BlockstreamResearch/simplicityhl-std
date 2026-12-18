use simplex::elements::{Elements, FinalTransaction, TestContext, UnitMode};
use simplex::fuzz::FuzzProgramTrait;
use simplex::program::ProgramSchema;
use simplex::{Outcome, Rejection};

use crate::common::unit::{self, UnitTx};

pub trait DispatchCase: Sized + 'static {
    type Program: FuzzProgramTrait<Elements>;

    const PROGRAM_NAME: &'static str = "program";

    fn arguments() -> <Self::Program as ProgramSchema>::Arguments;

    fn into_witness(self) -> <Self::Program as ProgramSchema>::Witness;

    fn program() -> Self::Program;

    fn transaction(&self) -> Option<FinalTransaction> {
        None
    }

    /// Used for cases when the `Case` can't express needed transaction with `FinalTransaction` API.
    fn unit_tx(&self) -> UnitTx {
        self.transaction().into()
    }

    #[track_caller]
    fn accepts(self, ctx: &TestContext<UnitMode>) {
        self.check(ctx, Outcome::Accepted);
    }

    #[track_caller]
    fn rejects(self, ctx: &TestContext<UnitMode>, rejection: Rejection) {
        self.check(ctx, Outcome::Rejected(rejection));
    }

    #[track_caller]
    fn check(self, ctx: &TestContext<UnitMode>, expect: Outcome) {
        let tx = self.unit_tx();

        unit::check_in(
            ctx,
            Self::program().as_ref(),
            self.into_witness(),
            tx,
            expect,
        );
    }
}
