//! Builds the `cgp` crate for a target without `std`.
//!
//! The crate is `#![no_std]` and uses the macros and the logging components, so a build for a
//! target that has no `std` fails if any crate in the tree needs it. The `alloc` feature turns on
//! the items that need an allocator, so the same crate checks both paths:
//!
//! ```sh
//! cargo check -p cgp-no-std-tests --target x86_64-unknown-none
//! cargo check -p cgp-no-std-tests --features alloc --target x86_64-unknown-none
//! ```
//!
//! See cgp-knowledge-base/cgp/reference/crates-and-features.md.

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

use cgp::prelude::*;

/// A component, so the build exercises the component macros.
#[cgp_component(Greeter)]
pub trait CanGreet {
    /// Greets.
    fn greet(&self) -> &'static str;
}

/// A provider for the component.
#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> &'static str {
        "Hello"
    }
}

/// A component with `#[derive_dispatch]`, so the build exercises its walk and `UseDispatch`
/// impl, which name only core items.
#[cgp_component(Sizer)]
#[derive_dispatch]
pub trait CanSize<T> {
    /// The value's size.
    fn size(&self, #[dispatch] value: &T) -> usize;
}

/// A component with `#[derive_dispatch]` on the receiver, so the build exercises its walk and
/// `UseDispatch` impl too.
#[cgp_component(Weigher)]
#[derive_dispatch]
pub trait HasWeight {
    /// The value's weight.
    fn weight(#[dispatch] &self) -> usize;
}

/// A component with `#[derive_dyn_dispatch]`, so the build exercises its dyn-compatible trait and
/// `UseDynDispatch` impl, which name only core items.
#[cgp_component(Ranker)]
#[derive_dyn_dispatch]
pub trait CanRank<T> {
    /// The value's rank.
    fn rank(&self, #[dispatch] value: &T) -> u32;
}

/// A provider for the values behind the trait objects.
#[cgp_impl(new RankByValue)]
impl Ranker<u32> {
    fn rank(&self, value: &u32) -> u32 {
        *value
    }
}

/// A plain trait with `#[cgp_auto_dispatch]`, so the build exercises its walk and blanket impl,
/// which name only core items, with a method's own type parameter and an associated type.
#[cgp_auto_dispatch]
pub trait HasLength {
    /// The length's type.
    type Length;

    /// The value's length, scaled by `scale`.
    fn length<S: Into<u32>>(&self, scale: S) -> Self::Length;
}

/// A function-style trait, so the build exercises `#[cgp_fn]`.
#[cgp_fn]
pub fn double_count(&self, #[implicit] count: u32) -> u32 {
    count * 2
}

/// A `&str` implicit argument, which reads any `AsRef<str>` field and so needs no
/// allocator.
#[cgp_fn]
pub fn greet_name(&self, #[implicit] name: &str) -> &str {
    name
}

/// An `Option<&str>` implicit argument, which reads any `Option<U>` whose `U`
/// implements `AsRef<str>` through `OptionAsRef`, so it needs no allocator either.
#[cgp_fn]
pub fn greet_nickname(&self, #[implicit] nickname: Option<&str>) -> Option<&str> {
    nickname
}

/// A module, so the build exercises `#[cgp_module]`'s inner items, aliases, and traits.
#[cgp_module]
#[use_type(HasErrorType.Error)]
pub mod counts {
    use cgp::prelude::HasErrorType;

    /// A count and the error it failed with.
    pub struct Failed {
        /// The count.
        pub count: u32,
        /// The error.
        pub error: Error,
    }

    /// Doubles the context's count.
    pub fn doubled(&self, #[implicit] count: u32) -> u32 {
        count * 2
    }

    /// Records a failed count.
    pub fn failed(count: u32, error: Error) -> Failed {
        Failed { count, error }
    }
}

/// A builder step, so the build exercises `#[builder]` and the record derive's forwarded wiring.
#[cgp_fn]
#[builder(count => build_count)]
pub fn initial_count(&self) -> u32 {
    1
}

/// A record that the builder step builds.
#[derive(CgpData)]
pub struct Counter {
    /// The count.
    pub count: u32,
}

/// A finalizing composite builder, which finishes the build of any record whose steps it chains.
#[cgp_builder]
#[finalize]
#[use_builder(BuildCount)]
pub fn finish_counter(self) -> Self::Target {
    self.build_count()
}

/// Builds a counter through the builder step, and again through the composite.
pub fn new_counter() -> Counter {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};

    let counter = Counter::builder().build_count().finalize_build();
    debug_assert_eq!(counter.count, Counter::builder().finish_counter().count);
    counter
}

/// A context that wires the components.
pub struct App;

delegate_components! {
    App {
        open RankerComponent;

        GreeterComponent: GreetHello,

        @RankerComponent.u32: RankByValue,
        @RankerComponent.<'a> &'a (dyn DynDispatchRanker<App> + 'a):
            cgp::core::component::UseDynDispatch,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

/// A call through a borrowed trait object, which needs no allocator.
pub fn rank_any(value: &dyn DynDispatchRanker<App>) -> u32 {
    App.rank(&value)
}

/// A `#[handle_error]` function, so the build exercises the magic methods' expansion through the
/// error traits with a context, and the message type.
#[cgp_fn]
#[handle_error]
pub fn check_count(&self, #[implicit] count: u32) -> Result<u32, Error> {
    if count <= 3 {
        Ok(count)
    } else {
        Err(raise_error!("count {count} is above 3"))
    }
}

/// A logger that discards its calls, so the build exercises the logging components and their
/// details without an allocator.
pub struct DiscardEvent;

#[cgp_impl(DiscardEvent)]
impl<'a, Level> cgp::core::log::Logger<Level, LogEvent<'a>> {
    fn log(_level: Level, _event: LogEvent<'a>) {}
}

/// A context that wires the logging components for every level.
pub struct LogApp;

delegate_components! {
    LogApp {
        cgp::core::log::LoggerComponent: DiscardEvent,
        cgp::core::log::LoggerWithContextComponent: cgp::core::log::IgnoreLog,
        cgp::core::log::LogFilterComponent: cgp::core::log::EnableLog,
    }
}

/// A `#[handle_log]` function without a receiver, so the build exercises the magic macros'
/// expansion, with a static site and borrowed fields.
#[cgp_fn]
#[handle_log]
pub fn log_count(count: u32) {
    log_info!(count = count, name = "no_std"; "counted");
}

/// A `#[handle_log]` function with a receiver, so the build exercises the call through
/// `CanLogWithContext`.
#[cgp_fn]
#[handle_log]
pub fn log_state(&self, count: u32) {
    log_warn!(count = count; "state");
}

/// Calls of `log_count` and `log_state` on a context, so the build instantiates both expansions.
pub fn log_from_app(count: u32) {
    LogApp::log_count(count);
    LogApp.log_state(count);
}

/// A `String` as a log field value, which needs an allocator.
#[cfg(feature = "alloc")]
pub fn string_log_value(value: &alloc::string::String) -> &dyn cgp::core::log::LogValue {
    value
}

/// A type-level string, so the build exercises the type-level primitives.
pub type NameTag = Symbol!("name");

/// A provider that needs an allocator, compiled only with the `alloc` feature.
#[cfg(feature = "alloc")]
#[cgp_impl(new GreetWithAlloc)]
impl Greeter {
    fn greet(&self) -> &'static str {
        let greeting = alloc::string::String::from("Hello");
        alloc::boxed::Box::leak(greeting.into_boxed_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_context_greets() {
        assert_eq!(App.greet(), "Hello");
    }

    #[test]
    fn a_borrowed_trait_object_has_the_rank_of_its_value() {
        assert_eq!(rank_any(&7_u32), 7);
    }
}
