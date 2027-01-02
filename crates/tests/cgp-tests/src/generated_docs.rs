//! Every macro that declares a public item documents it.
//!
//! The module denies `missing_docs`, so this file fails to compile if a macro
//! stops emitting a doc line for an item it generates. It lives in the library
//! crate rather than an integration target because `missing_docs` only fires on
//! items exported from a library; a test binary exports nothing. The snapshot
//! modules pin the text of the generated docs, and this pins their presence.

#![deny(missing_docs)]
// A doc comment on a macro invocation is consumed by the macro, which emits it on
// the generated items, so rustdoc never sees it here.
#![allow(unused_doc_comments)]

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::prelude::*;

/// A component, whose marker struct the macro documents.
#[cgp_component(Greeter)]
pub trait CanGreet {
    /// Greets.
    fn greet(&self) -> String;
}

/// A provider, whose struct the macro documents.
#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello".to_owned()
    }
}

/// A generic provider, whose struct and `PhantomData` field the macro documents.
#[cgp_impl(new GreetWith<Name>)]
impl<Name> Greeter
where
    Name: Send + Sync,
{
    fn greet(&self) -> String {
        "Hello".to_owned()
    }
}

/// A function-style trait, whose trait and method the macro documents.
#[cgp_fn]
pub fn greet_fn(&self, #[implicit] name: &str) -> String {
    name.to_owned()
}

/// A builder step's source: the macro documents its trait, and its step's trait, `Output` type,
/// and method.
#[cgp_fn]
#[builder(count => build_count)]
pub fn count_fn(&self) -> u32 {
    1
}

/// A composite builder: the macro documents its trait, its `Output` type, and its method.
#[cgp_builder]
#[use_builder(BuildCount => Counted)]
pub fn build_counted(self) -> Counted {
    self.build_count()
}

/// A `#[handle_error]` function, whose trait and method the macro documents.
#[cgp_fn]
#[handle_error]
pub fn fail_fn(&self) -> Result<(), Error> {
    Err(raise_error!("failed"))
}

/// A module, whose trait, associated types, and methods the macro documents, and whose type's
/// alias takes the type's own doc.
#[cgp_module]
#[use_type(HasErrorType.Error)]
pub mod probe_module {
    use cgp::prelude::HasErrorType;

    /// A failure that holds the context's error.
    pub struct ProbeFailure {
        /// The error.
        pub error: Error,
    }

    /// A type without abstract types.
    pub struct ProbeMarker;

    pub fn probe_marker() -> ProbeMarker {
        ProbeMarker
    }

    pub fn probe_failure(error: Error) -> ProbeFailure {
        ProbeFailure { error }
    }
}

/// A component for the `#[handle_error]` provider, whose marker struct the macro documents.
#[cgp_component(Failer)]
#[use_type(HasErrorType.Error)]
pub trait CanFail {
    /// Fails.
    fn fail(&self) -> Result<(), Error>;
}

/// A `#[handle_error]` provider, whose struct the macro documents.
#[cgp_impl(new FailWithMessage)]
#[handle_error]
impl Failer {
    fn fail(&self) -> Result<(), Error> {
        Err(raise_error!("failed"))
    }
}

/// A component with `#[derive_dyn]`, whose dyn-compatible trait and methods the macro documents.
#[cgp_component(Notifier)]
#[derive_dyn]
pub trait CanNotify {
    /// Notifies.
    fn notify(&self, message: &str) -> String;
}

/// A component with `#[derive_dispatch]`, whose hidden walk and `UseDispatch` impl the
/// `missing_docs` lint checks.
#[cgp_component(Classifier)]
#[derive_dispatch]
pub trait CanClassify<T> {
    /// The class a value belongs to.
    type Class;

    /// Classifies.
    fn classify(&self, #[dispatch] value: &T) -> Self::Class;
}

/// A component with `#[derive_dispatch]` on the receiver and an imported type. The
/// `missing_docs` lint checks its hidden walk, with the walk's equality bound, and its
/// `UseDispatch` impl.
#[cgp_component(Validator)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanValidate {
    /// Validates.
    fn validate(#[dispatch] &self) -> Result<(), Error>;
}

/// A component with `#[derive_dyn_dispatch]`, whose dyn-compatible trait, associated type, and
/// methods the macro documents.
#[cgp_component(Describer)]
#[derive_dyn_dispatch]
pub trait CanDescribe<T> {
    /// The description's type.
    type Description;

    /// Describes.
    fn describe(&self, #[dispatch] value: &T) -> Self::Description;
}

/// An abstract type. The macro documents its key, the short name, and the module of that name.
#[cgp_type]
pub trait HasProbeType {
    /// The probe type.
    type Probe;
}

/// A getter, whose component the macro documents.
#[cgp_getter]
pub trait HasProbeGetter {
    /// Reads the probe.
    fn probe(&self) -> &str;
}

/// An auto getter, whose blanket impl the macro documents.
#[cgp_auto_getter]
pub trait HasProbeField {
    /// Reads the field.
    fn probe_field(&self) -> &str;
}

/// A computer, whose provider struct the macro documents.
#[cgp_computer]
pub fn probe_computer(input: u32) -> u32 {
    input
}

/// A producer, whose provider struct the macro documents.
#[cgp_producer]
pub fn probe_producer() -> u32 {
    1
}

/// A dispatch trait, whose walk and helper traits the macro hides from the docs with
/// `#[doc(hidden)]`. Its method shares the walks' method name, `dispatch`, and takes an argument,
/// and its associated type takes a helper trait.
#[cgp_auto_dispatch]
pub trait CanProbeDispatch {
    /// The probe's output.
    type Output;

    /// Dispatches.
    fn dispatch(&self, input: u32) -> Self::Output;
}

/// A namespace, whose struct, trait, and associated type the macro documents.
cgp_namespace! {
    new ProbeNamespace: DefaultNamespace {
        @cgp.core.error.ErrorTypeProviderComponent: UseType<String>,
    }
}

/// A wiring table, whose struct the macro documents.
delegate_components! {
    new ProbeTable {
        GreeterComponent: GreetHello,
    }
}

/// A record, whose partial builder the derive documents.
#[derive(CgpData)]
pub struct ProbeRecord {
    /// A field.
    pub field: u32,
}

/// A variant, whose partial extractor the derive documents.
#[derive(CgpData)]
pub enum ProbeVariant {
    /// A variant.
    A(u32),
}
