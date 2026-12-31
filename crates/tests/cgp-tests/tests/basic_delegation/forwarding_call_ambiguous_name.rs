//! A component whose methods share their names with methods of other traits that apply to every
//! context: a trait of Rust's prelude, a supertrait, and an extension trait in scope.
//!
//! Each generated impl that forwards a call names the trait that it calls, so a call through the
//! component runs the component's method. The test calls the consumer impl over a direct entry, an
//! `open` entry, and a `UseDelegate` table, the impl for `UseContext`, and contexts that are a
//! tuple, an array, and a reference.
//!
//! See cgp-knowledge-base/cgp/implementation/functions/derive/delegated_impls.md.

use cgp::core::component::UseContext;
use cgp::prelude::*;

pub trait HasName {
    fn name(&self) -> String {
        "the supertrait's name".to_owned()
    }
}

pub trait Describe {
    fn describe(&self) -> String {
        "the extension's description".to_owned()
    }
}

impl<T: ?Sized> Describe for T {}

#[cgp_component(Reporter)]
#[derive_delegate(UseDelegate<Topic>)]
pub trait CanReport<Topic>: HasName {
    // `From` and `Into` are in the prelude, and implemented for every type.
    fn from(topic: Topic) -> String;

    fn into(self, topic: Topic) -> String;

    fn name(&self) -> String;

    fn describe(&self) -> String;
}

pub struct Sales;

#[cgp_impl(new ReportByMethod)]
#[uses(HasName)]
impl<Topic> Reporter<Topic> {
    fn from(_topic: Topic) -> String {
        "from".to_owned()
    }

    fn into(self, _topic: Topic) -> String {
        "into".to_owned()
    }

    fn name(&self) -> String {
        "name".to_owned()
    }

    fn describe(&self) -> String {
        "describe".to_owned()
    }
}

pub struct DirectApp;

delegate_components! {
    DirectApp {
        ReporterComponent: ReportByMethod,
    }
}

pub struct OpenApp;

delegate_components! {
    OpenApp {
        open ReporterComponent;

        @ReporterComponent.Sales: ReportByMethod,
    }
}

pub struct TableApp;

delegate_components! {
    TableApp {
        ReporterComponent: UseDelegate<new TopicReporters {
            Sales: ReportByMethod,
        }>,
    }
}

delegate_components! {
    (u8, u16) {
        ReporterComponent: ReportByMethod,
    }
}

delegate_components! {
    [u8; 2] {
        ReporterComponent: ReportByMethod,
    }
}

delegate_components! {
    &'static str {
        ReporterComponent: ReportByMethod,
    }
}

impl HasName for DirectApp {}
impl HasName for OpenApp {}
impl HasName for TableApp {}
impl HasName for (u8, u16) {}
impl HasName for [u8; 2] {}
impl HasName for &'static str {}

// Property: for all contexts wired to `ReportByMethod`, each method of `CanReport` gives its own
// name, which no other trait's method does.
fn check_consumer<Context: CanReport<Sales>>(context: Context) {
    assert_eq!(<Context as CanReport<Sales>>::from(Sales), "from");
    assert_eq!(CanReport::<Sales>::name(&context), "name");
    assert_eq!(CanReport::<Sales>::describe(&context), "describe");
    assert_eq!(CanReport::into(context, Sales), "into");
}

#[test]
fn consumer_calls_reach_the_component_through_each_table() {
    check_consumer(DirectApp);
    check_consumer(OpenApp);
    check_consumer(TableApp);
}

#[test]
fn consumer_calls_reach_the_component_for_each_kind_of_context() {
    check_consumer((1u8, 2u16));
    check_consumer([1u8, 2]);
    check_consumer("app");
}

// Property: `UseContext` gives what the context's own implementation gives.
#[test]
fn use_context_calls_reach_the_consumer_trait() {
    assert_eq!(
        <UseContext as Reporter<DirectApp, Sales>>::from(Sales),
        "from"
    );
    assert_eq!(
        <UseContext as Reporter<DirectApp, Sales>>::name(&DirectApp),
        "name"
    );
    assert_eq!(
        <UseContext as Reporter<DirectApp, Sales>>::describe(&DirectApp),
        "describe"
    );
    assert_eq!(
        <UseContext as Reporter<DirectApp, Sales>>::into(DirectApp, Sales),
        "into"
    );
}

#[cgp_component(BaseRunner)]
pub trait CanRunBase {
    fn run(&self) -> &'static str;
}

#[cgp_component(Runner)]
#[extend(CanRunBase)]
pub trait CanRun {
    fn run(&self) -> &'static str;
}

#[cgp_impl(new RunBase)]
impl BaseRunner {
    fn run(&self) -> &'static str {
        "base"
    }
}

#[cgp_impl(new RunAfterBase)]
#[uses(CanRunBase)]
impl Runner {
    fn run(&self) -> &'static str {
        "after base"
    }
}

delegate_components! {
    DirectApp {
        BaseRunnerComponent: RunBase,
        RunnerComponent: RunAfterBase,
    }
}

// Property: a component and its supertrait component each run their own method of one name.
#[test]
fn a_supertrait_component_may_have_the_same_method() {
    assert_eq!(CanRunBase::run(&DirectApp), "base");
    assert_eq!(CanRun::run(&DirectApp), "after base");
}
