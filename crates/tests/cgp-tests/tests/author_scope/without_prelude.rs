//! Every macro expands in a module without Rust's prelude, so no expansion takes a name such as
//! `Result`, `Ok`, `String`, or `AsRef` from the author's scope.
//!
//! The module imports each name that its own code uses. It also imports the three that an expansion
//! takes from the scope on purpose: `String` for the field of a `&str` getter, `Box` for the
//! mutable extractor of an empty variant, both of which `cgp` cannot name without `alloc`, and
//! `Sized` for `?Sized`.
//!
//! See cgp-knowledge-base/cgp/implementation/framework.md#names-of-the-standard-library.

#![no_implicit_prelude]

use ::cgp::core::component::{DefaultImpls1, UseDispatch, UseDyn, WithProvider};
use ::cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use ::cgp::core::field::impls::{CloneField, UseField};
use ::cgp::extra::error::{DisplayError, ReturnError};
use ::cgp::prelude::{
    CgpData, DefaultNamespace, Enum, FormattedArguments, HasErrorType, HasField, Path, PhantomData,
    Product, Struct, Sum, Symbol, UseType, async_trait, cgp_auto_dispatch, cgp_auto_getter,
    cgp_builder, cgp_component, cgp_computer, cgp_fn, cgp_getter, cgp_impl, cgp_module,
    cgp_namespace, cgp_new_provider, cgp_producer, cgp_type, check_components,
    delegate_and_check_components, delegate_components,
};
use ::core::marker::Sized;
use ::core::option::Option;
use ::core::prelude::v1::{derive, test};
use ::std::string::String;

// The components, with each attribute that adds items.

#[cgp_component(Greeter)]
#[derive_dyn]
#[derive_delegate(UseGreeters<Kind>)]
pub trait CanGreet<Kind> {
    fn greet(&self, times: usize) -> usize;
}

pub struct UseGreeters<Table>(pub PhantomData<Table>);

#[cgp_impl(new GreetByName)]
impl<Kind> Greeter<Kind> {
    fn greet(&self, #[implicit] name: &str, times: usize) -> usize {
        name.len() * times
    }
}

#[cgp_impl(new GreetTwice<Inner>)]
#[use_provider(Inner: Greeter<Kind>)]
impl<Kind, Inner> Greeter<Kind> {
    fn greet(&self, times: usize) -> usize {
        Inner::greet(self, times) * 2
    }
}

#[cgp_impl(new GreetOnce)]
#[default_impl(u32 in DefaultImpls1<GreeterComponent>)]
impl Greeter<u32> {
    fn greet(&self, times: usize) -> usize {
        times
    }
}

#[cgp_type]
#[prefix(@scope.types in DefaultNamespace)]
pub trait HasUnitType {
    type Unit;
}

#[cgp_type { name: SlotTypeAtProviderComponent<Tag>, provider: SlotTypeAtProvider }]
pub trait HasSlotTypeAt<Tag> {
    type Slot;
}

#[cgp_component(Runner)]
#[async_trait]
#[use_type(HasErrorType.Error)]
pub trait CanRun {
    async fn run(&self) -> ::core::result::Result<usize, Error>;
}

#[cgp_new_provider]
impl<Context> Runner<Context> for RunNothing
where
    Context: HasErrorType,
{
    async fn run(_context: &Context) -> ::core::result::Result<usize, Context::Error> {
        ::core::result::Result::Ok(0)
    }
}

#[cgp_impl(new RunOrFail)]
#[handle_error]
#[handle_log]
impl Runner {
    async fn run(&self, #[implicit] count: usize) -> ::core::result::Result<usize, Error> {
        log_info!(count = count; "running {count}");
        if count == 0 {
            return ::core::result::Result::Err(raise_error!("nothing to run"));
        }
        ::core::result::Result::Ok(count)
    }
}

#[cgp_component(Measurer)]
#[derive_dispatch]
pub trait CanMeasure<Value> {
    fn measure(&self, #[dispatch] value: &Value) -> usize;
}

#[cgp_impl(new MeasureItself)]
impl Measurer<usize> {
    fn measure(&self, value: &usize) -> usize {
        *value
    }
}

#[cgp_auto_dispatch]
pub trait CanCount {
    type Total;

    fn count(&self, by: usize) -> Self::Total;
}

pub struct Step(pub usize);

impl CanCount for Step {
    type Total = usize;

    fn count(&self, by: usize) -> usize {
        self.0 * by
    }
}

// Functions, getters, modules, and builder steps, with each kind of read.

#[cgp_fn]
pub fn read_all(
    &self,
    #[implicit] name: &str,
    #[implicit] nick: Option<&str>,
    #[implicit] items: &[u8],
    #[implicit] count: usize,
    #[implicit(CloneField)] unit: Unit,
) -> usize {
    let Unit = unit;
    name.len() + items.len() + count + nick.map_or(0, str::len)
}

#[cgp_fn]
pub fn write_items(&mut self, #[implicit] items: &mut [u8]) {
    items[0] = 9;
}

#[cgp_auto_getter]
pub trait HasScalars {
    fn name(&self) -> &str;
    fn nick(&self) -> Option<&str>;
    fn items(&self) -> &[u8];
    fn count(&self) -> usize;
}

#[cgp_auto_getter]
pub trait HasNameAndItemsMut {
    fn name(&mut self) -> &mut str;
    fn items(&mut self) -> &mut [u8];
}

#[cgp_getter]
pub trait HasTitle {
    fn title(&self) -> &str;
}

#[cgp_getter]
pub trait HasBytes {
    fn bytes(&self) -> &[u8];
}

#[cgp_getter]
pub trait HasBytesMut {
    fn bytes_mut(&mut self) -> &mut [u8];
}

#[cgp_getter]
pub trait HasAlias {
    fn alias(&self) -> Option<&str>;
}

#[cgp_module]
#[use_type(HasUnitType.Unit)]
pub mod reports {
    use ::core::prelude::v1::derive;

    use super::HasUnitType;

    #[derive(::core::clone::Clone)]
    pub struct Report {
        pub unit: Unit,
    }

    struct Total(usize);

    pub fn new_report(unit: Unit) -> Report {
        Report { unit }
    }

    pub fn total(&self, #[implicit] count: usize) -> usize {
        let Total(total) = Self::wrap(count);
        total
    }

    fn wrap(count: usize) -> Total {
        Total(count)
    }
}

#[cgp_fn]
#[builder(second => build_second)]
pub fn make_second(&self, #[implicit] first: usize) -> usize {
    first + 1
}

#[cgp_fn]
#[handle_error]
#[builder(first => init_first)]
pub fn make_first(value: usize) -> ::core::result::Result<usize, Error> {
    if value == 0 {
        return ::core::result::Result::Err(raise_error!("zero"));
    }
    ::core::result::Result::Ok(value)
}

#[cgp_builder]
#[use_type(HasErrorType.Error)]
#[use_builder(InitFirst, BuildSecond)]
#[finalize]
pub fn make_pair(value: usize) -> ::core::result::Result<Pair, Error> {
    ::core::result::Result::Ok(Self::init_first(value)?.build_second())
}

// The handlers.

#[cgp_computer]
pub fn double(value: usize) -> usize {
    value * 2
}

#[cgp_computer]
pub fn checked(value: usize) -> ::core::result::Result<usize, usize> {
    ::core::result::Result::Ok(value)
}

#[cgp_computer]
pub async fn later(value: usize) -> usize {
    value
}

#[cgp_producer]
pub fn seven() -> usize {
    7
}

// The data derives and the type-level macros.

#[derive(::core::clone::Clone, ::core::fmt::Debug)]
pub struct Unit;

#[derive(CgpData, ::core::fmt::Debug, ::core::cmp::PartialEq)]
pub struct Pair {
    pub first: usize,
    pub second: usize,
}

#[derive(CgpData)]
pub struct Single {
    pub name: String,
}

#[derive(CgpData)]
pub struct Tuple(pub usize, pub u8);

#[derive(CgpData)]
pub enum Shape<T> {
    Known(usize),
    Other(T),
}

#[derive(CgpData)]
pub enum Steps {
    Short(Step),
    Long(Step),
}

/// An enum with an empty variant, whose mutable extractor needs `Box` in scope.
pub mod status {
    use ::cgp::prelude::CgpData;
    use ::core::marker::Sized;
    use ::core::prelude::v1::derive;
    use ::std::boxed::Box;

    #[derive(CgpData)]
    pub enum Status {
        Open(usize),
        Closed,
    }
}

pub type Shapes = (
    Struct! { first: usize },
    Enum! { Known(usize) },
    Product![usize, u8],
    Sum![usize, u8],
    Path!(@scope.types),
);

// The wiring.

cgp_namespace! {
    new ScopeNamespace: DefaultNamespace {
        @scope.types.UnitTypeProviderComponent: UseType<Unit>,
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub nick: ::core::option::Option<String>,
    pub items: ::std::vec::Vec<u8>,
    pub count: usize,
    pub unit: Unit,
    pub greeter: ::std::sync::Arc<dyn DynGreeter<App, u16>>,
}

delegate_components! {
    App {
        namespace ScopeNamespace;
        open { GreeterComponent, MeasurerComponent };

        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,

        @GreeterComponent.u8: GreetTwice<GreetByName>,
        @GreeterComponent.u16: UseDyn<Symbol!("greeter")>,
        @MeasurerComponent.usize: MeasureItself,
        @MeasurerComponent.Shape<usize>: UseDispatch,

        slot_type_at_provider::Slot<u8>: UseType<Unit>,
        RunnerComponent: RunNothing,
        TitleGetterComponent: UseField<Symbol!("name")>,
        BytesGetterComponent: WithProvider<UseField<Symbol!("items")>>,
        BytesMutGetterComponent: UseField<Symbol!("items")>,
        AliasGetterComponent: WithProvider<UseField<Symbol!("nick")>>,
    }
}

check_components! {
    App {
        GreeterComponent: [u8, u16],
        MeasurerComponent: [usize, Shape<usize>],
        SlotTypeAtProviderComponent<u8>: u8,
        [RunnerComponent, TitleGetterComponent, BytesGetterComponent, UnitTypeProviderComponent],
    }
}

delegate_and_check_components! {
    Single {
        TitleGetterComponent: UseField<Symbol!("name")>,
    }
}

delegate_components! {
    Pair {
        open ErrorRaiserComponent;

        ErrorTypeProviderComponent: UseType<String>,
        @ErrorRaiserComponent.String: ReturnError,
        @ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
    }
}

// Property: the expansions do what they do beside the prelude, for one call of each kind.
#[test]
fn the_macros_work_without_the_prelude() {
    let mut app = App {
        name: ::core::convert::From::from("abc"),
        nick: ::core::option::Option::Some(::core::convert::From::from("de")),
        items: ::std::vec![1, 2],
        count: 4,
        unit: Unit,
        greeter: ::std::sync::Arc::new(::cgp::core::component::AsDyn::<GreetByName>::new()),
    };

    ::std::assert_eq!(<App as CanGreet<u8>>::greet(&app, 1), 6);
    ::std::assert_eq!(<App as CanGreet<u16>>::greet(&app, 1), 3);
    ::std::assert_eq!(app.measure(&Shape::Other(5usize)), 5);
    ::std::assert_eq!(Steps::Short(Step(2)).count(3), 6);
    ::std::assert_eq!(app.read_all(), 11);
    ::std::assert_eq!(app.title(), "abc");

    app.write_items();
    HasNameAndItemsMut::items(&mut app)[1] = 8;
    ::std::assert_eq!(app.bytes(), [9, 8]);
    app.bytes_mut()[0] = 7;
    ::std::assert_eq!(app.bytes(), [7, 8]);
}

// Property: a composite builds its record, and its error arrives.
#[test]
fn a_composite_works_without_the_prelude() {
    ::std::assert!(::core::matches!(
        Pair::make_pair(1),
        ::core::result::Result::Ok(Pair {
            first: 1,
            second: 2
        })
    ));
    ::std::assert_eq!(Pair::make_pair(0).unwrap_err(), "zero");
}
