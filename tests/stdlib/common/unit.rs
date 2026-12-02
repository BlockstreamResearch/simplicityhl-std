use simplex::program::{Program, ProgramError, ProgramTrait};
use simplex::provider::SimplicityNetwork;
use simplex::simplicityhl::elements::{OutPoint, Script, Txid};
use simplex::simplicityhl::simplicity::bit_machine::ExecutionError;
use simplex::simplicityhl::{WitnessValues, elements};
use simplex::transaction::{FinalTransaction, PartialInput, PartialOutput, ProgramInput, UTXO};

use crate::common::core::Expect;

const AMOUNT: u64 = 1_000;
const OP_PUSHNUM_1: elements::opcodes::All = elements::opcodes::all::OP_PUSHNUM_1;

pub type UnitTx = Option<FinalTransaction>;

pub fn run(
    program: &Program,
    witness: impl Into<WitnessValues>,
    tx: UnitTx,
) -> Result<(), ProgramError> {
    let network = SimplicityNetwork::default_regtest();
    let witness = witness.into();

    let (pst, _) = unit_transaction(program, witness.clone(), tx, network)
        .extract_pst()
        .expect("the unit transaction is explicit");

    program.execute(&pst, &witness, 0, &network).map(|_| ())
}

/// A case that fails before the program runs (e.g. a malformed witness) panics instead of
/// matching `expect`.
#[track_caller]
pub fn check(program: &Program, witness: impl Into<WitnessValues>, expect: Expect) {
    check_in(program, witness, None, expect);
}

/// A case that fails before the program runs (e.g. a malformed witness) panics instead of
/// matching `expect`.
#[track_caller]
pub fn check_in(program: &Program, witness: impl Into<WitnessValues>, tx: UnitTx, expect: Expect) {
    match outcome(run(program, witness, tx)) {
        Ok(actual) => assert_eq!(actual, expect, "unexpected program outcome"),
        Err(error) => panic!("the case failed before the program ran: {error}"),
    }
}

fn outcome(result: Result<(), ProgramError>) -> Result<Expect, ProgramError> {
    let execution = match result {
        Ok(()) => return Ok(Expect::Ok),
        Err(ProgramError::Pruning(execution) | ProgramError::Execution(execution)) => execution,
        Err(other) => return Err(other),
    };

    match execution {
        ExecutionError::JetFailed(_) => Ok(Expect::AssertFailed),
        ExecutionError::ReachedPrunedBranch(_) => Ok(Expect::PrunedBranch),
        other => Err(ProgramError::Execution(other)),
    }
}

fn unit_transaction(
    program: &Program,
    witness: WitnessValues,
    tx: UnitTx,
    network: SimplicityNetwork,
) -> FinalTransaction {
    let asset = network.policy_asset();
    let utxo = UTXO::explicit(
        OutPoint::new(Txid::from_byte_array([0xf0; 32]), 0),
        program.get_script_pubkey(&network),
        AMOUNT,
        asset,
    );

    let input = PartialInput::new(utxo);
    let program_input = ProgramInput::new(Box::new(program.clone()), witness);

    let Some(mut ft) = tx else {
        let mut ft = FinalTransaction::new();

        ft.add_program_input(input, program_input, None);
        ft.add_output(PartialOutput::new(
            Script::from(vec![OP_PUSHNUM_1.into_u8()]),
            AMOUNT,
            asset,
        ));

        return ft;
    };

    match ft.inputs_mut().first_mut() {
        Some(first) => {
            first.partial_input = input;
            first.program_input = Some(program_input);
        }
        None => ft.add_program_input(input, program_input, None),
    }

    ft
}

/// Stamps node-free `#[test]` edge cases for the common operations of one width.
///
/// Each case runs the program locally through `common::unit` via
/// (`DispatchCase::accepts` / `DispatchCase::rejects`).
///
/// # Usage
///
/// ```ignore
/// mod unit {
///     uint_unit_tests!(Case);
/// }
/// ```
///
/// The argument is the width's [`MathCase`](crate::common::case::MathCase). Invoke the macro inside its own
/// module: it brings `use` items, `type T` and a `case` helper into scope.
///
/// # How to expand it
///
/// **Add a case** to an existing operation: add a line to its `*_boundaries` test,
/// `case(<op>, a, b, expected).accepts()` or `.rejects(<reason>)`.
/// - `<op>` is a `CommonOp` variant (`CheckedAdd`, `Add`, ..., `Ge`).
/// - `expected` is `Option<T>`; `gt` / `ge` read `Some(_)` as `true` and `None` as `false`.
/// - `<reason>` is `AssertFailed` for a wrong value, or `PrunedBranch` for `unwrap(None)`
///   (a safe op that overflows, or a `Some` expected from a checked op that returns `None`).
///
/// **Add an operation:** add its `CommonOp` variant, then a `// N. <op>` section with a
/// `#[test] fn <op>_boundaries()`. `N` must match `is_selected(N, ..)` in `math.simf`.
///
/// Use generic bounds (`T::ZERO`, `T::ONE`, `T::MAX`, `T::HALF_MAX`, `T::MUL_BOUND`)
/// so that every width that invokes the macro gets the case.
#[macro_export]
macro_rules! uint_unit_tests {
    ($c:ty) => {
        use $crate::common::case::{DispatchCase, MathCase};
        use $crate::common::core::Expect::{AssertFailed, PrunedBranch};
        use $crate::common::uint::CommonOp::*;
        use $crate::common::uint::TestUint;

        type T = <$c as MathCase>::Uint;

        fn case(op: $crate::common::uint::CommonOp, a: T, b: T, expected: Option<T>) -> $c {
            <$c>::new(op as u8, a, b, expected)
        }

        // 0. checked_add
        #[test]
        fn checked_add_boundaries() {
            case(CheckedAdd, T::HALF_MAX, T::HALF_MAX, Some(T::MAX - T::ONE)).accepts();
            case(CheckedAdd, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(CheckedAdd, T::MAX, T::ONE, None).accepts();
            case(CheckedAdd, T::MAX, T::MAX, None).accepts();
            case(CheckedAdd, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
            case(CheckedAdd, T::ONE, T::ONE, None).rejects(AssertFailed);
            case(CheckedAdd, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
        }

        // 1. add
        #[test]
        fn add_boundaries() {
            case(Add, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(Add, T::MAX, T::ONE, Some(T::ZERO)).rejects(PrunedBranch);
            case(Add, T::ONE, T::ONE, Some(T::ONE)).rejects(AssertFailed);
        }

        // 2. checked_sub
        #[test]
        fn checked_sub_boundaries() {
            case(CheckedSub, T::MAX, T::MAX, Some(T::ZERO)).accepts();
            case(CheckedSub, T::MAX, T::ZERO, Some(T::MAX)).accepts();
            case(CheckedSub, T::ZERO, T::ONE, None).accepts();
            case(CheckedSub, T::ZERO, T::MAX, None).accepts();
            case(CheckedSub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
            case(CheckedSub, T::ONE, T::ZERO, None).rejects(AssertFailed);
        }

        // 3. sub
        #[test]
        fn sub_boundaries() {
            case(Sub, T::ONE, T::ONE, Some(T::ZERO)).accepts();
            case(Sub, T::ZERO, T::ONE, Some(T::MAX)).rejects(PrunedBranch);
            case(Sub, T::MAX, T::ONE, Some(T::MAX)).rejects(AssertFailed);
        }

        // 4. checked_mul
        #[test]
        fn checked_mul_boundaries() {
            let below = T::MUL_BOUND - T::ONE;

            case(CheckedMul, below, below, Some(below * below)).accepts();
            case(CheckedMul, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(CheckedMul, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
            case(CheckedMul, T::MUL_BOUND, T::MUL_BOUND, None).accepts();
            case(CheckedMul, T::MAX, T::ONE + T::ONE, None).accepts();
            case(CheckedMul, T::MAX, T::ONE + T::ONE, Some(T::MAX - T::ONE)).rejects(PrunedBranch);
            case(CheckedMul, T::ONE, T::ONE, Some(T::ZERO)).rejects(AssertFailed);
        }

        // 5. mul
        #[test]
        fn mul_boundaries() {
            case(Mul, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(Mul, T::MUL_BOUND, T::MUL_BOUND, Some(T::ZERO)).rejects(PrunedBranch);
        }

        // 6. checked_div
        #[test]
        fn checked_div_boundaries() {
            case(CheckedDiv, T::MAX, T::ONE, Some(T::MAX)).accepts();
            case(CheckedDiv, T::MAX, T::MAX, Some(T::ONE)).accepts();
            case(CheckedDiv, T::ONE, T::MAX, Some(T::ZERO)).accepts();
            case(CheckedDiv, T::MAX, T::ZERO, None).accepts();
            case(CheckedDiv, T::ZERO, T::ZERO, None).accepts();
            case(CheckedDiv, T::MAX, T::ZERO, Some(T::ZERO)).rejects(PrunedBranch);
            case(CheckedDiv, T::MAX, T::ONE, None).rejects(AssertFailed);
        }

        // 7. div
        #[test]
        fn div_boundaries() {
            case(Div, T::MAX, T::MAX, Some(T::ONE)).accepts();
            case(Div, T::MAX, T::ZERO, Some(T::ZERO)).rejects(PrunedBranch);
        }

        // 8. gt
        // `Some(_)` encodes `true`, `None` encodes `false`.
        #[test]
        fn gt_boundaries() {
            case(Gt, T::MAX, T::MAX - T::ONE, Some(T::ZERO)).accepts();
            case(Gt, T::ONE, T::ZERO, Some(T::ZERO)).accepts();
            case(Gt, T::MAX, T::MAX, None).accepts();
            case(Gt, T::ZERO, T::ZERO, None).accepts();
            case(Gt, T::ZERO, T::MAX, None).accepts();
            case(Gt, T::MAX, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
        }

        // 9. ge
        #[test]
        fn ge_boundaries() {
            case(Ge, T::MAX, T::MAX, Some(T::ZERO)).accepts();
            case(Ge, T::ZERO, T::ZERO, Some(T::ZERO)).accepts();
            case(Ge, T::MAX, T::ZERO, Some(T::ZERO)).accepts();
            case(Ge, T::MAX - T::ONE, T::MAX, None).accepts();
            case(Ge, T::MAX - T::ONE, T::MAX, Some(T::ZERO)).rejects(AssertFailed);
        }
    };
}
