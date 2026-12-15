use std::fmt::Debug;

use simplex::fuzz::proptest::strategy::Strategy;
use simplex::fuzz::{Expect, FuzzCase, FuzzProgramValues, Mutations, Scenario};
use simplex::program::ProgramSchema;
use simplex::simplicityhl::Arguments;
use simplex::transaction::FinalTransaction;
use simplex::{FuzzMode, TestContext};

use crate::common::case::DispatchCase;

const DEFAULT_SPENT_INPUT: usize = 0;

type WitnessOf<C> = <<C as DispatchCase>::Program as ProgramSchema>::Witness;

type Binding<C> = Box<dyn Fn(&mut WitnessOf<C>, &FuzzCase<'_>)>;

pub struct FuzzConfig<C: DispatchCase> {
    scenario: Scenario,
    mutations: Option<Mutations>,
    bind: Option<Binding<C>>,
    require: Option<Binding<C>>,
}

impl<C: DispatchCase> FuzzConfig<C> {
    pub fn new(tx: FinalTransaction) -> Self {
        Self {
            scenario: Scenario::new(tx),
            mutations: None,
            bind: None,
            require: None,
        }
    }

    pub fn mutations(mut self, mutations: Mutations) -> Self {
        self.mutations = Some(mutations);
        self
    }

    /// Sets witness fields from the built case. Unlike [`Self::requires_witness`], the engine does
    /// not try the generated values in their place.
    pub fn binds_witness(
        mut self,
        bind: impl Fn(&mut WitnessOf<C>, &FuzzCase<'_>) + 'static,
    ) -> Self {
        self.bind = Some(Box::new(bind));
        self
    }

    pub fn requires_witness(
        mut self,
        require: impl Fn(&mut WitnessOf<C>, &FuzzCase<'_>) + 'static,
    ) -> Self {
        self.require = Some(Box::new(require));
        self
    }
}

impl<C: DispatchCase> Default for FuzzConfig<C> {
    fn default() -> Self {
        Self {
            scenario: Scenario::default(),
            mutations: None,
            bind: None,
            require: None,
        }
    }
}

pub fn accepts<C, T>(
    context: &TestContext<FuzzMode>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    accepts_with(context, FuzzConfig::default(), inputs, build);
}

pub fn rejects<C, T>(
    context: &TestContext<FuzzMode>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    rejects_with(context, FuzzConfig::default(), inputs, build);
}

/// [`accepts`] set up by `config`.
pub fn accepts_with<C, T>(
    context: &TestContext<FuzzMode>,
    config: FuzzConfig<C>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    run(context, config, inputs, build, |_| Expect::Accept, false);
}

/// [`rejects`] set up by `config`.
pub fn rejects_with<C, T>(
    context: &TestContext<FuzzMode>,
    config: FuzzConfig<C>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    run(context, config, inputs, build, |_| Expect::Reject, true);
}

/// Runs the cases set up by `config`. `spec` decides from each case whether the contract
/// must accept it.
pub fn check<C, T>(
    context: &TestContext<FuzzMode>,
    config: FuzzConfig<C>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
    spec: impl Fn(&FuzzCase<'_>) -> Expect + 'static,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    run(context, config, inputs, build, spec, false);
}

pub fn run<C, T>(
    context: &TestContext<FuzzMode>,
    config: FuzzConfig<C>,
    inputs: impl Strategy<Value = T> + 'static,
    build: impl Fn(T) -> C + 'static,
    spec: impl Fn(&FuzzCase<'_>) -> Expect + 'static,
    allow_unspendable: bool,
) where
    C: DispatchCase,
    T: Debug + 'static,
{
    let FuzzConfig {
        mut scenario,
        mutations,
        bind,
        require,
    } = config;

    let arguments: Arguments = C::arguments().into();
    let values = inputs.prop_map(move |input| {
        FuzzProgramValues::from((arguments.clone(), build(input).into_witness().into()))
    });

    let mut program = scenario
        .add::<C::Program>(C::PROGRAM_NAME)
        .spends(DEFAULT_SPENT_INPUT)
        .custom_strategy(values);

    if let Some(bind) = bind {
        program = program.bind_witness(bind);
    }

    if let Some(require) = require {
        program.requires_witness(require);
    }

    let mut engine = context.engine(scenario).spec(spec);

    if let Some(mutations) = mutations {
        engine = engine.mutations(mutations);
    }

    if allow_unspendable {
        engine = engine.allow_unspendable();
    }

    engine.run();
}

/// The witness the program of `C` runs with in `case`.
pub fn witness<C: DispatchCase>(case: &FuzzCase<'_>) -> WitnessOf<C>
where
    WitnessOf<C>: Clone,
{
    case.program::<C::Program>(C::PROGRAM_NAME)
        .witness()
        .clone()
}

/// [`Expect::Accept`] when `accept` holds, [`Expect::Reject`] otherwise.
pub fn accept_if(accept: bool) -> Expect {
    if accept {
        Expect::Accept
    } else {
        Expect::Reject
    }
}
