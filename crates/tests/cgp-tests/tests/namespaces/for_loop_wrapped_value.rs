//! A `for <..> in ..` loop whose value is not the plain loop variable.
//!
//! The loop's variable stands for the provider that the table holds, and the entry
//! gets the value as the loop writes it. So a loop can wrap each default in a
//! higher-order provider, or give one fixed provider to every key of the table.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/delegate_components.md and
//! cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<T> {
    fn show(&self, value: &T) -> String;
}

#[cgp_impl(new ShowPlain)]
impl<T: ToString> Shower<T> {
    fn show(&self, value: &T) -> String {
        value.to_string()
    }
}

#[cgp_impl(new ShowNothing)]
impl<T> Shower<T> {
    fn show(&self, _value: &T) -> String {
        String::new()
    }
}

#[cgp_impl(new ShowInBrackets<Inner>)]
#[use_provider(Inner: Shower<T>)]
impl<Inner, T> Shower<T> {
    fn show(&self, value: &T) -> String {
        format!("[{}]", Inner::show(self, value))
    }
}

// One default without the wrapper, and one that is the wrapper itself.
cgp_namespace! {
    new ShowDefaults {
        u8: ShowPlain,
        u16: ShowInBrackets<ShowPlain>,
    }
}

pub struct WrappingApp;

delegate_components! {
    WrappingApp {
        open ShowerComponent;

        for <T, Provider> in ShowDefaults {
            @ShowerComponent.T: ShowInBrackets<Provider>,
        }
    }
}

// Property: for all entries `T: P` of the table, the context shows a `T` as
// `ShowInBrackets<P>` does.
#[test]
fn loop_wraps_a_default_without_the_wrapper() {
    assert_eq!(WrappingApp.show(&1u8), "[1]");
}

// Concern: the wrapper could be read as a pattern on the default, which would drop
// one of the two pairs of brackets.
#[test]
fn loop_wraps_a_default_that_is_the_wrapper() {
    assert_eq!(WrappingApp.show(&2u16), "[[2]]");
}

pub struct SilentApp;

delegate_components! {
    SilentApp {
        open ShowerComponent;

        for <T, Provider> in ShowDefaults {
            @ShowerComponent.T: ShowNothing,
        }
    }
}

// Property: for all keys `T` of the table, a loop with a fixed provider wires `T`
// to that provider, whatever the table holds for it.
#[test]
fn loop_gives_a_fixed_provider_to_each_key() {
    assert_eq!(SilentApp.show(&1u8), "");
    assert_eq!(SilentApp.show(&2u16), "");
}
