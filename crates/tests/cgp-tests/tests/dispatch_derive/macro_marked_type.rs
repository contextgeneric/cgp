//! A `#[derive_dispatch]` component declared by a `macro_rules!` macro, whose marked argument's
//! type reaches `#[cgp_component]` through a `$t:ty` fragment.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dispatch.md.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

macro_rules! encoder_component {
    ($marked:ty) => {
        #[cgp_component(Encoder)]
        #[derive_dispatch]
        pub trait CanEncode<T> {
            fn encode(&self, #[dispatch] value: $marked) -> String;
        }
    };
}

encoder_component!(&T);

#[derive(CgpData)]
pub enum FooBar {
    Foo(Foo),
    Bar(Bar),
}

pub struct Foo;

pub struct Bar;

#[cgp_impl(new EncodeFoo)]
impl Encoder<Foo> {
    fn encode(&self, _value: &Foo) -> String {
        "foo".to_owned()
    }
}

#[cgp_impl(new EncodeBar)]
impl Encoder<Bar> {
    fn encode(&self, _value: &Bar) -> String {
        "bar".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.Foo: EncodeFoo,
        @EncoderComponent.Bar: EncodeBar,
        @EncoderComponent.FooBar: UseDispatch,
    }
}

// Concern: a `$t:ty` fragment reaches the macro as an invisible group around `&T`, so a check that
//   matches the type's syntax could reject `&T` as a marked argument of the wrong type.
// Handled: the preprocessing step reads through an invisible group as through parentheses.
// Property: for every variant `V(p)` of `FooBar`, `App.encode(&FooBar::V(p))` equals
//   `App.encode(&p)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn macro_declared_component_dispatches() {
    assert_eq!(App.encode(&FooBar::Foo(Foo)), App.encode(&Foo));
    assert_eq!(App.encode(&FooBar::Bar(Bar)), App.encode(&Bar));
}
