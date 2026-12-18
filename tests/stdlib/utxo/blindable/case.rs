use simplex::elements::{Elements, FinalTransaction};
use simplex::fuzz::FuzzProgramTrait;
use simplex::program::{ProgramFactory, ProgramSchema};
use simplex::simplicityhl::elements::TxOut;

use crate::common::case::DispatchCase;
use crate::utxo::tx_utils::{IndexType, Repr};

pub type Witness<B> = <<B as Blindable>::Program as ProgramSchema>::Witness;

/// The functions of a [`Blindable`]'s test program, by `function_index`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FunctionToTest {
    Explicit = 0,
    Confidential = 1,
    ExplicitInput = 2,
    ConfidentialInput = 3,
    ExplicitOutput = 4,
    ConfidentialOutput = 5,
    CurrentExplicit = 6,
    CurrentConfidential = 7,
}

impl FunctionToTest {
    pub const ALL: [FunctionToTest; 8] = [
        FunctionToTest::Explicit,
        FunctionToTest::Confidential,
        FunctionToTest::ExplicitInput,
        FunctionToTest::ConfidentialInput,
        FunctionToTest::ExplicitOutput,
        FunctionToTest::ConfidentialOutput,
        FunctionToTest::CurrentExplicit,
        FunctionToTest::CurrentConfidential,
    ];

    /// The function a witness's `function_index` selects.
    pub fn from_index(index: u8) -> Self {
        let function = Self::ALL[usize::from(index)];

        assert_eq!(function as u8, index, "`ALL` is in `function_index` order");
        function
    }

    pub fn is_explicit(self) -> bool {
        matches!(
            self,
            FunctionToTest::Explicit
                | FunctionToTest::ExplicitInput
                | FunctionToTest::ExplicitOutput
                | FunctionToTest::CurrentExplicit
        )
    }

    /// Whether the function reads inputs, outputs or both by index; none for the current
    /// functions, which read the input the program spends.
    pub fn index_types(self) -> &'static [IndexType] {
        match self {
            FunctionToTest::Explicit | FunctionToTest::Confidential => {
                &[IndexType::Input, IndexType::Output]
            }
            FunctionToTest::ExplicitInput | FunctionToTest::ConfidentialInput => {
                &[IndexType::Input]
            }
            FunctionToTest::ExplicitOutput | FunctionToTest::ConfidentialOutput => {
                &[IndexType::Output]
            }
            FunctionToTest::CurrentExplicit | FunctionToTest::CurrentConfidential => &[],
        }
    }
}

/// The part of an input or output one test program checks, which can be explicit or blinded,
/// and where its witness carries it.
pub trait Blindable: 'static {
    type Program: FuzzProgramTrait<Elements>;
    type Explicit: Wrong;
    type Confidential: Wrong;

    const PROGRAM_NAME: &'static str;
    /// The representations in which it is explicit.
    const EXPLICIT: &'static [Repr];
    /// The representations in which it is confidential.
    const CONFIDENTIAL: &'static [Repr];

    fn arguments() -> <Self::Program as ProgramSchema>::Arguments;

    /// A witness that calls `function` at input or output `index`, as `index_type` says, and
    /// expects zeros.
    fn witness(function: FunctionToTest, index_type: IndexType, index: u32) -> Witness<Self>;

    fn function_index(witness: &Witness<Self>) -> u8;

    fn position(witness: &mut Witness<Self>) -> (IndexType, &mut u32);

    fn set_explicit(witness: &mut Witness<Self>, expected: Self::Explicit);

    fn set_confidential(witness: &mut Witness<Self>, expected: Self::Confidential);

    /// Panics when this part of `txout` is confidential.
    fn explicit(txout: &TxOut) -> Self::Explicit;

    /// Panics when this part of `txout` is explicit.
    fn confidential(txout: &TxOut) -> Self::Confidential;
}

/// A value the test programs compare.
pub trait Wrong: Copy + 'static {
    /// Values that differ from `self` in exactly one component.
    fn wrong(self) -> Vec<Self>;
}

/// The parity of a commitment.
impl Wrong for u8 {
    fn wrong(self) -> Vec<Self> {
        vec![self ^ 1]
    }
}

/// The amount.
impl Wrong for u64 {
    fn wrong(self) -> Vec<Self> {
        vec![self ^ 1]
    }
}

/// An asset ID or the x coordinate of a commitment, off in its first or its last byte, so that a
/// comparison of only one half shows.
impl Wrong for [u8; 32] {
    fn wrong(self) -> Vec<Self> {
        [0, 31]
            .into_iter()
            .map(|byte| {
                let mut wrong = self;
                wrong[byte] ^= 1;
                wrong
            })
            .collect()
    }
}

impl<A: Wrong, B: Wrong> Wrong for (A, B) {
    fn wrong(self) -> Vec<Self> {
        let (a, b) = self;

        a.wrong()
            .into_iter()
            .map(|a| (a, b))
            .chain(b.wrong().into_iter().map(|b| (a, b)))
            .collect()
    }
}

/// The value a case expects: explicit for the explicit functions, its commitments for the
/// confidential ones.
pub enum Expected<B: Blindable> {
    Explicit(B::Explicit),
    Confidential(B::Confidential),
}

impl<B: Blindable> Clone for Expected<B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B: Blindable> Copy for Expected<B> {}

impl<B: Blindable> Expected<B> {
    /// `B`'s part of `txout` as `function` reads it.
    pub fn read(function: FunctionToTest, txout: &TxOut) -> Self {
        if function.is_explicit() {
            Expected::Explicit(B::explicit(txout))
        } else {
            Expected::Confidential(B::confidential(txout))
        }
    }

    pub fn wrong(self) -> Vec<Self> {
        match self {
            Expected::Explicit(value) => {
                value.wrong().into_iter().map(Expected::Explicit).collect()
            }
            Expected::Confidential(value) => value
                .wrong()
                .into_iter()
                .map(Expected::Confidential)
                .collect(),
        }
    }

    pub fn set(self, witness: &mut Witness<B>) {
        match self {
            Expected::Explicit(value) => B::set_explicit(witness, value),
            Expected::Confidential(value) => B::set_confidential(witness, value),
        }
    }
}

pub struct Case<B: Blindable> {
    witness: Witness<B>,
    tx: Option<FinalTransaction>,
}

impl<B: Blindable> Case<B> {
    /// Calls `function` at input or output `index`, as `index_type` says. The current functions
    /// ignore both, so their cases name the spent input for the fuzz bindings.
    pub fn new(function: FunctionToTest, index_type: IndexType, index: u32) -> Self {
        Self {
            witness: B::witness(function, index_type, index),
            tx: None,
        }
    }

    pub fn expect(mut self, expected: Expected<B>) -> Self {
        expected.set(&mut self.witness);
        self
    }

    pub fn in_tx(mut self, tx: FinalTransaction) -> Self {
        self.tx = Some(tx);
        self
    }
}

impl<B: Blindable> DispatchCase for Case<B> {
    type Program = B::Program;

    const PROGRAM_NAME: &'static str = B::PROGRAM_NAME;

    fn arguments() -> <B::Program as ProgramSchema>::Arguments {
        B::arguments()
    }

    fn into_witness(self) -> Witness<B> {
        self.witness
    }

    fn program() -> B::Program {
        *B::Program::instantiate_program(B::arguments())
    }

    fn transaction(&self) -> Option<FinalTransaction> {
        self.tx.clone()
    }
}

/// Stamps the `#[simplex::unit]` entry points for one [`Blindable`].
///
/// It contains NO test logic. It only emits a module per [`FunctionToTest`] holding a concrete
/// `fn` for each scenario that applies to that function, which calls the generic scenario of
/// the same name in `blindable::unit`.
///
/// # Usage
///
/// In the blindable's `unit.rs`, after `impl Blindable for <type>` in its `case.rs`:
///
/// ```ignore
/// use crate::utxo::asserts::amount::case::Amount;
///
/// crate::blindable_unit_tests!(Amount);
/// ```
///
/// # How to expand it
///
/// **Add a new scenario** (e.g. `rejects_truncated_value`):
/// 1. Write the logic as a generic function in `blindable::unit`:
///    `pub fn rejects_truncated_value<B: Blindable>(ctx: &TestContext<UnitMode>, function: FunctionToTest) { ... }`.
/// 2. Add its name to the scenario list of every function it applies to below. That alone
///    generates a `#[simplex::unit]` for it in every blindable that calls `blindable_unit_tests!`.
///
/// **Add a new function:** add its variant to [`FunctionToTest`] (and `FunctionToTest::ALL`),
/// then add a `<module> => <variant>: [<scenarios>];` line below.
///
/// **Remove a scenario:** delete its generic function and its name from every list.
///
/// The names in the scenario lists must match the generic function names exactly; each stub
/// calls `$crate::utxo::blindable::unit::<name>::<$blindable>(&ctx, FunctionToTest::<variant>)`.
///
/// The first rule fans a `blindable_unit_tests!($blindable)` call out to the internal `@stamp`
/// rule, which emits one `mod` per function and one `#[simplex::unit]` stub per scenario in its list.
#[macro_export]
macro_rules! blindable_unit_tests {
    ($blindable:ty) => {
        $crate::blindable_unit_tests!(@stamp $blindable;
            explicit => Explicit:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            confidential => Confidential:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            explicit_input => ExplicitInput:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            confidential_input => ConfidentialInput:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            explicit_output => ExplicitOutput:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            confidential_output => ConfidentialOutput:
                [accepts, rejects_wrong_value, rejects_other_repr, rejects_missing_index];
            explicit_current => CurrentExplicit:
                [accepts, rejects_wrong_value, rejects_other_repr];
            confidential_current => CurrentConfidential:
                [accepts, rejects_wrong_value, rejects_other_repr];
        );
    };

    (@stamp $blindable:ty; $($module:ident => $function:ident: [$($scenario:ident),*];)*) => {
        $(
            mod $module {
                #[allow(unused_imports)]
                use super::*;

                $(
                    #[simplex::unit]
                    fn $scenario(
                        ctx: simplex::elements::TestContext<simplex::elements::UnitMode>,
                    ) {
                        $crate::utxo::blindable::unit::$scenario::<$blindable>(
                            &ctx,
                            $crate::utxo::blindable::case::FunctionToTest::$function,
                        );
                    }
                )*
            }
        )*
    };
}

/// Stamps the `#[simplex::fuzz]` entry points for one [`Blindable`].
///
/// It contains NO test logic. It only maps each test name to a concrete `fn` that calls a
/// generic scenario in `blindable::fuzz`.
///
/// The engine blinds outputs with random factors, so no fuzz binds `ConfidentialOutput`.
///
/// # Usage
///
/// In the blindable's `fuzz.rs`, after `impl Blindable for <type>` in its `case.rs`:
///
/// ```ignore
/// use crate::utxo::asserts::amount::case::Amount;
///
/// crate::blindable_fuzz_tests!(Amount);
/// ```
///
/// # How to expand it
///
/// **Run a scenario on another function:** add `<name> => <scenario>(<variant>),` to the
/// `functions` list below. The stub calls
/// `blindable::fuzz::<scenario>::<$blindable>(&context, FunctionToTest::<variant>)`.
///
/// **Add a scenario over all functions** (e.g. `rejects_swapped_entries`):
/// 1. Write the logic as a generic function in `blindable::fuzz`:
///    `pub fn rejects_swapped_entries<B: Blindable>(context: &TestContext<FuzzMode>) { ... }`.
/// 2. Add its name to the `other` list below. That alone generates a `#[simplex::fuzz]` for it
///    in every blindable that calls `blindable_fuzz_tests!`.
///
/// **Remove a test:** delete its entry from the list, and its generic function if nothing else
/// calls it.
///
/// The first rule fans a `blindable_fuzz_tests!($blindable)` call out to the internal `@stamp`
/// rule, which emits one `#[simplex::fuzz]` stub per entry in the `functions` and `other` lists.
#[macro_export]
macro_rules! blindable_fuzz_tests {
    ($blindable:ty) => {
        $crate::blindable_fuzz_tests!(@stamp $blindable;
            functions: [
                explicit_matches => matches(Explicit),
                confidential_matches_input => matches(Confidential),
                explicit_input_matches => matches(ExplicitInput),
                confidential_input_matches => matches(ConfidentialInput),
                explicit_output_matches => matches(ExplicitOutput),
                explicit_current_matches => matches(CurrentExplicit),
                confidential_current_matches => matches(CurrentConfidential),
                explicit_rejects_wrong_value => rejects_wrong_value(Explicit),
                confidential_rejects_wrong_value_input => rejects_wrong_value(Confidential),
                explicit_input_rejects_wrong_value => rejects_wrong_value(ExplicitInput),
                confidential_input_rejects_wrong_value => rejects_wrong_value(ConfidentialInput),
                explicit_output_rejects_wrong_value => rejects_wrong_value(ExplicitOutput),
                explicit_current_rejects_wrong_value => rejects_wrong_value(CurrentExplicit),
                confidential_current_rejects_wrong_value => rejects_wrong_value(CurrentConfidential),
            ];
            other: [
                explicit_functions_reject_confidential,
                confidential_functions_reject_explicit,
            ];
        );
    };

    (
        @stamp $blindable:ty;
        functions: [$($name:ident => $scenario:ident($function:ident)),* $(,)?];
        other: [$($other:ident),* $(,)?];
    ) => {
        $(
            #[simplex::fuzz]
            fn $name(context: simplex::elements::TestContext<simplex::elements::FuzzMode>) {
                $crate::utxo::blindable::fuzz::$scenario::<$blindable>(
                    &context,
                    $crate::utxo::blindable::case::FunctionToTest::$function,
                );
            }
        )*

        $(
            #[simplex::fuzz]
            fn $other(context: simplex::elements::TestContext<simplex::elements::FuzzMode>) {
                $crate::utxo::blindable::fuzz::$other::<$blindable>(&context);
            }
        )*
    };
}
