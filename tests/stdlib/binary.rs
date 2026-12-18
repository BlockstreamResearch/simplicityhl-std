use simplex::Outcome;
use simplex::elements::{TestContext, UnitMode};

use simplicityhl_std::artifacts::tests::binary::BinaryProgram as BinaryTestProgram;
use simplicityhl_std::artifacts::tests::binary::derived_binary::{
    BinaryArguments as BinaryTestArguments, BinaryWitness as BinaryTestWitness,
};

use crate::common::unit;

#[simplex::unit]
fn all_ops(ctx: TestContext<UnitMode>) {
    let program = BinaryTestProgram::new(BinaryTestArguments {});

    unit::check(
        &ctx,
        program.as_ref(),
        BinaryTestWitness {},
        Outcome::Accepted,
    );
}
