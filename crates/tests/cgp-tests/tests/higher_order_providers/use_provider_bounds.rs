//! The forms that `#[use_provider]` takes beside one plain provider trait: a
//! comma-separated list of providers, and a full bound, with an associated-type
//! binding, a higher-ranked lifetime, or a lifetime bound.
//!
//! Property: a comma ends a provider's bounds, and each trait bound gets the
//! context as its first type argument, whatever else the bound has.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_provider.md.

use cgp::extra::handler::Computer;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_impl;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_component(Picker)]
pub trait CanPick<'a> {
    fn pick(&self, items: &'a [u32]) -> &'a u32;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "hello".to_owned()
    }
}

#[cgp_impl(new GreetWorld)]
impl Greeter {
    fn greet(&self) -> String {
        "world".to_owned()
    }
}

#[cgp_impl(new PickLast)]
impl<'a> Picker<'a> {
    fn pick(&self, items: &'a [u32]) -> &'a u32 {
        items.last().expect("the list is not empty")
    }
}

#[cgp_computer]
fn double(value: u32) -> u32 {
    value * 2
}

// Shows: each provider of the list has a predicate of its own, with the context
// first, and the binding `Output = u32` stays behind the other arguments.
snapshot_cgp_impl! {
    #[cgp_impl(new GreetAndCount<First, Count>)]
    #[use_provider(First: Greeter, Count: Computer<(), u32, Output = u32>)]
    impl<First, Count> Greeter {
        fn greet(&self) -> String {
            let count = Count::compute(self, PhantomData::<()>, 2);
            format!("{} {}", First::greet(self), count + 1)
        }
    }

    expand_greet_and_count(output) {
        insta::assert_snapshot!(output, @r#"
        impl<__Context__, First, Count> Greeter<__Context__> for GreetAndCount<First, Count>
        where
            First: Greeter<__Context__>,
            Count: Computer<__Context__, (), u32, Output = u32>,
        {
            fn greet(__context__: &__Context__) -> String {
                let count = Count::compute(__context__, PhantomData::<()>, 2);
                format!("{} {}", First::greet(__context__), count + 1)
            }
        }
        impl<__Context__, First, Count> IsProviderFor<GreeterComponent, __Context__, ()>
        for GreetAndCount<First, Count>
        where
            First: IsProviderFor<GreeterComponent, __Context__, ()> + Greeter<__Context__>,
            Count: Computer<__Context__, (), u32, Output = u32>,
        {}
        ///Provider `GreetAndCount` for [`Greeter`].
        pub struct GreetAndCount<First, Count>(pub ::core::marker::PhantomData<(First, Count)>);
        "#)
    }
}

#[cgp_fn]
#[use_provider(First: Greeter + 'static, Pick: for<'b> Picker<'b>,)]
pub fn greet_and_pick<First, Pick>(&self, second: &str) -> String {
    let items = [3, 5];
    format!(
        "{} {second} {}",
        First::greet(self),
        Pick::pick(self, &items)
    )
}

pub struct Hello;

pub struct World;

delegate_components! {
    Hello {
        GreeterComponent: GreetAndCount<GreetHello, Double>,
    }
}

delegate_components! {
    World {
        GreeterComponent: GreetAndCount<GreetWorld, Double>,
    }
}

#[test]
fn each_listed_provider_is_called() {
    assert_eq!(Hello.greet(), "hello 5");
    assert_eq!(World.greet(), "world 5");
}

#[test]
fn a_bound_may_have_lifetimes() {
    let greeting = GreetAndPick::<GreetHello, PickLast>::greet_and_pick(&Hello, "and");
    assert_eq!(greeting, "hello and 5");
}
