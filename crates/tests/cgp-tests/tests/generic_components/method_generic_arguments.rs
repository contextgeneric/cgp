//! A component whose methods have generic parameters that no argument gives: a type, a const, and
//! a type that only a projection of it names, also beside a lifetime and an `impl Trait` argument.
//!
//! Each generated impl that forwards a call passes the method's type and const parameters on. The
//! test calls the consumer impl over a direct entry, an `open` entry, and a `UseDelegate` table,
//! and the impl for `UseContext`.
//!
//! See cgp-knowledge-base/cgp/implementation/functions/derive/delegated_impls.md.

use core::fmt::Display;

use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Measurer)]
#[derive_delegate(UseDelegate<Unit>)]
pub trait CanMeasure<Unit> {
    fn size<T>(&self) -> usize;

    fn repeat<const N: usize>(&self) -> usize;

    fn total<T: Iterator>(&self, first: T::Item, second: T::Item) -> u64
    where
        T::Item: Into<u64>;

    fn label<'a, T, const N: usize>(
        &self,
        prefix: &'a str,
        suffix: impl Display,
    ) -> (&'a str, String);
}

pub struct Bytes;

#[cgp_impl(new MeasureInBytes)]
impl<Unit> Measurer<Unit> {
    fn size<T>(&self) -> usize {
        size_of::<T>()
    }

    fn repeat<const N: usize>(&self) -> usize {
        N
    }

    fn total<T: Iterator>(&self, first: T::Item, second: T::Item) -> u64
    where
        T::Item: Into<u64>,
    {
        first.into() + second.into()
    }

    fn label<'a, T, const N: usize>(
        &self,
        prefix: &'a str,
        suffix: impl Display,
    ) -> (&'a str, String) {
        (prefix, format!("{} {N} {suffix}", size_of::<T>()))
    }
}

pub struct DirectApp;

delegate_components! {
    DirectApp {
        MeasurerComponent: MeasureInBytes,
    }
}

pub struct OpenApp;

delegate_components! {
    OpenApp {
        open MeasurerComponent;

        @MeasurerComponent.Bytes: MeasureInBytes,
    }
}

pub struct TableApp;

delegate_components! {
    TableApp {
        MeasurerComponent: UseDelegate<new UnitMeasurers {
            Bytes: MeasureInBytes,
        }>,
    }
}

// Property: for all contexts wired to `MeasureInBytes`, each method sees the type and const
// arguments of the call.
fn check_consumer<Context: CanMeasure<Bytes>>(context: &Context) {
    assert_eq!(context.size::<u32>(), 4);
    assert_eq!(context.size::<u8>(), 1);
    assert_eq!(context.repeat::<3>(), 3);
    assert_eq!(context.total::<std::vec::IntoIter<u8>>(1, 2), 3);
    assert_eq!(context.label::<u16, 5>("a", 'b'), ("a", "2 5 b".to_owned()));
}

#[test]
fn consumer_calls_pass_the_generic_arguments_through_each_table() {
    check_consumer(&DirectApp);
    check_consumer(&OpenApp);
    check_consumer(&TableApp);
}

// Property: `UseContext` passes the same arguments to the context's own implementation.
#[test]
fn use_context_passes_the_generic_arguments() {
    type Provider = UseContext;

    assert_eq!(
        <Provider as Measurer<DirectApp, Bytes>>::size::<u32>(&DirectApp),
        4
    );
    assert_eq!(
        <Provider as Measurer<DirectApp, Bytes>>::repeat::<3>(&DirectApp),
        3
    );
    assert_eq!(
        <Provider as Measurer<DirectApp, Bytes>>::total::<std::vec::IntoIter<u8>>(&DirectApp, 1, 2),
        3
    );
    assert_eq!(
        <Provider as Measurer<DirectApp, Bytes>>::label::<u16, 5>(&DirectApp, "a", 'b'),
        ("a", "2 5 b".to_owned())
    );
}
