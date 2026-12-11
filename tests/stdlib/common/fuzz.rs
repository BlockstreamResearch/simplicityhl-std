use std::fmt::Debug;
use std::ops::{BitXor, Shl};

use simplex::fuzz::proptest::prop_oneof;
use simplex::fuzz::proptest::strategy::{BoxedStrategy, Strategy};
use simplex::fuzz::{Expect, FuzzCase, FuzzProgramValues, Mutations, Scenario};
use simplex::program::ProgramSchema;
use simplex::simplicityhl::Arguments;
use simplex::transaction::FinalTransaction;
use simplex::{FuzzMode, TestContext};

use crate::common::case::DispatchCase;
use crate::common::uint::TestUint;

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

fn run<C, T>(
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

/// Two different values.
pub fn arb_distinct<T: PartialEq + Debug>(
    values: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = (T, T)> {
    let values: BoxedStrategy<T> = values.boxed();

    (values.clone(), values).prop_filter("distinct values", |(a, b)| a != b)
}

/// Two different values, half of the time one bit apart, the closest that unequal values get.
pub fn arb_distinct_near<T>(
    values: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = (T, T)>
where
    T: TestUint + Shl<u32, Output = T> + BitXor<Output = T> + Debug + 'static,
{
    let values: BoxedStrategy<T> = values.boxed();

    prop_oneof![
        arb_distinct(values.clone()),
        (values, 0..T::BITS).prop_map(|(a, bit)| (a, a ^ (T::ONE << bit))),
    ]
}
