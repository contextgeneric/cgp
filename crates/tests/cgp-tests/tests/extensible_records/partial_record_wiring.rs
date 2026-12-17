//! A record's partial records use the record's wiring.
//!
//! `#[derive(CgpData)]` and `#[derive(CgpRecord)]` give each `__Partial{Name}` two impls: a
//! `DelegateComponent` impl that names the record itself as the `Delegate`, and an `IsProviderFor`
//! impl that forwards to the record. Every provider wired on the record therefore serves its
//! partial records, with the partial record as the context. The tests cover a plain entry, an
//! `open` entry, and a `DefaultNamespace` path entry, on two marker configurations, then a generic
//! record and a record with a lifetime, whose impls copy the record's parameters. The snapshots in
//! `record_derive` and `generic_record` pin the impls' text.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md and
//! cgp-knowledge-base/cgp/reference/traits/has_builder.md.

use core::marker::PhantomData;

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::core::field::impls::{IsNothing, IsPresent};
use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::prelude::*;

#[cgp_component(Describer)]
pub trait CanDescribe {
    fn describe(&self) -> &'static str;
}

/// Names the context it runs on, so a test can see which context a call reached.
#[cgp_impl(new DescribeContext)]
impl Describer {
    fn describe(&self) -> &'static str {
        core::any::type_name::<Self>()
    }
}

#[cgp_component(Scaler)]
pub trait CanScale<Value> {
    fn scale(&self, value: Value) -> Value;
}

#[cgp_impl(new Double)]
impl Scaler<u32> {
    fn scale(&self, value: u32) -> u32 {
        value * 2
    }
}

#[derive(CgpData)]
pub struct App {
    pub name: String,
    pub count: u32,
}

delegate_components! {
    App {
        namespace DefaultNamespace;
        open ScalerComponent;

        DescriberComponent: DescribeContext,
        @ScalerComponent.u32: Double,
        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
    }
}

// Property: for each component App wires, by a plain entry, an `open` entry, or a
//   `DefaultNamespace` path, each partial record of App can use the component.
// Relies on: the provider blanket impls, which need `DelegateComponent` and `IsProviderFor` on
//   the type that delegates, here the partial record.
// Reaches: the empty partial record and one with a field present differ in their markers, so
//   each check resolves on its own configuration.
check_components! {
    #[check_trait(CheckEmptyPartialApp)]
    __PartialApp<IsNothing, IsNothing> {
        DescriberComponent,
        ScalerComponent: u32,
        ErrorTypeProviderComponent,
    }
}

check_components! {
    #[check_trait(CheckHalfPartialApp)]
    __PartialApp<IsPresent, IsNothing> {
        DescriberComponent,
        ScalerComponent: u32,
        ErrorTypeProviderComponent,
    }
}

fn error_type_of<Context: HasErrorType>(_context: &Context) -> &'static str {
    core::any::type_name::<Context::Error>()
}

// Property: for all partial records of App, a call to a wired component runs App's provider
//   with the partial record as the context.
// Relies on: the checks above for the wiring to resolve.
// Reaches: `builder()` gives the empty partial record, and `build_field` the one with `name`
//   present, so each call runs on a partial record, never on App.
#[test]
fn partial_records_run_the_record_providers() {
    let empty = App::builder();

    assert!(
        empty.describe().contains("__PartialApp"),
        "DescribeContext runs with the partial record as its context, got {}",
        empty.describe(),
    );
    assert_eq!(empty.scale(21u32), 42, "the open entry reaches Double");
    assert_eq!(
        error_type_of(&empty),
        core::any::type_name::<String>(),
        "the namespace path sets the partial record's error type",
    );

    let named = empty.build_field(PhantomData::<Symbol!("name")>, "app".to_owned());

    assert!(
        named.describe().contains("__PartialApp"),
        "the provider still runs after a field is built, got {}",
        named.describe(),
    );
    assert_eq!(named.scale(5u32), 10, "the open entry reaches Double");
}

#[derive(CgpData)]
pub struct Pair<T>
where
    T: Clone,
{
    pub first: T,
    pub second: T,
}

delegate_components! {
    <T: Clone> Pair<T> {
        DescriberComponent: DescribeContext,
    }
}

#[derive(CgpRecord)]
pub struct Borrowed<'a> {
    pub name: &'a str,
    pub count: u32,
}

delegate_components! {
    <'a> Borrowed<'a> {
        DescriberComponent: DescribeContext,
    }
}

// Property: the forwarding impls copy a record's type parameters, `where` clause, and lifetime,
//   so a generic record and a borrowed record forward like a plain one. `CgpRecord` emits the
//   impls as `CgpData` does.
// Relies on: the plain record's property above.
// Reaches: each partial record has one field present and one absent.
#[test]
fn generic_and_borrowed_records_forward_their_wiring() {
    let pair = Pair::<u8>::builder().build_field(PhantomData::<Symbol!("first")>, 1);
    let borrowed = Borrowed::builder().build_field(PhantomData::<Symbol!("count")>, 3);

    assert!(
        pair.describe().contains("__PartialPair<u8"),
        "the generic record forwards with its parameter, got {}",
        pair.describe(),
    );
    assert!(
        borrowed.describe().contains("__PartialBorrowed"),
        "the borrowed record forwards, got {}",
        borrowed.describe(),
    );
}
