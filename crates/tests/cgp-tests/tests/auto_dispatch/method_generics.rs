//! `#[cgp_auto_dispatch]` on methods with their own type and const parameters.
//!
//! The walk's method keeps the parameters, each variant's bound names none of them, and every
//! call through the walk names them explicitly, so a parameter that no input names still reaches
//! the payload. The tests also cover a type parameter beside an `impl Trait` argument and beside
//! an early-bound lifetime, which the explicit arguments leave to inference, and a const
//! parameter of an `async` method.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use core::fmt::Display;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

// Shows: the walk's method keeping `T`, a variant bound `__Value__: CanDescribe` that names no
// `T`, and each call through the walk passing `T` on as `::<T>`.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanDescribe {
        fn describe<T: Display>(&self, label: T) -> String;
    }

    expand_method_type_parameter(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanDescribe {
            fn describe<T: Display>(&self, label: T) -> String;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanDescribe__describe<'__a__, __Extractor__> {
            fn dispatch<T: Display>(__arg_0__: __Extractor__, __arg_1__: T) -> String;
        }
        impl<
            '__a__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanDescribe__describe<'__a__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: CanDescribe,
            __Rest__: __CgpDispatchWalk__CanDescribe__describe<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch<T: Display>(__arg_0__: __Extractor__, __arg_1__: T) -> String {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanDescribe>::describe::<T>(__value__, __arg_1__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanDescribe__describe<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch::<T>(__remainder__, __arg_1__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __Extractor__,
        > __CgpDispatchWalk__CanDescribe__describe<'__a__, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch<T: Display>(__arg_0__: __Extractor__, _: T) -> String {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanDescribe for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanDescribe__describe<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn describe<T: Display>(&self, __arg_1__: T) -> String {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanDescribe__describe<
                    '_,
                    _,
                >>::dispatch::<T>(HasExtractorRef::extractor_ref(self), __arg_1__)
            }
        }
        ")
    }
}

impl CanDescribe for Foo {
    fn describe<T: Display>(&self, label: T) -> String {
        format!("foo {label}")
    }
}

impl CanDescribe for Bar {
    fn describe<T: Display>(&self, label: T) -> String {
        format!("bar {label}")
    }
}

#[cgp_auto_dispatch]
pub trait CanCount {
    /// `N` appears in no input, so only an explicit argument can name it.
    fn count<const N: usize>(&self) -> usize;

    /// `N` appears only in the output.
    fn repeat<const N: usize>(&self) -> [&'static str; N];

    /// `T` appears only in the output.
    fn make<T: Default + Display>(&self) -> String;
}

impl CanCount for Foo {
    fn count<const N: usize>(&self) -> usize {
        N
    }

    fn repeat<const N: usize>(&self) -> [&'static str; N] {
        ["foo"; N]
    }

    fn make<T: Default + Display>(&self) -> String {
        format!("foo {}", T::default())
    }
}

impl CanCount for Bar {
    fn count<const N: usize>(&self) -> usize {
        2 * N
    }

    fn repeat<const N: usize>(&self) -> [&'static str; N] {
        ["bar"; N]
    }

    fn make<T: Default + Display>(&self) -> String {
        format!("bar {}", T::default())
    }
}

// Property: for all variants `FooBar::V(p)` and `T: Display`, `FooBar::V(p).describe(t)` returns
//   `p.describe(t)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its call misses the walk's first step.
#[test]
fn describe_passes_the_method_type_parameter_to_the_held_variant() {
    assert_eq!(FooBar::Foo(Foo).describe(7u8), "foo 7", "the first variant");
    assert_eq!(FooBar::Bar(Bar).describe("x"), "bar x", "the last variant");
}

// Property: for all variants `FooBar::V(p)` and every method `m` of `CanCount` with its own type
//   or const parameter `G`, `FooBar::V(p).m::<G>()` returns `p.m::<G>()`, whether `G` appears in
//   no input and no output, in the output only, or in a bound only.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step, which must
//   pass `G` on as well.
#[test]
fn count_passes_each_method_parameter_to_the_held_variant() {
    assert_eq!(FooBar::Foo(Foo).count::<3>(), 3, "count on Foo");
    assert_eq!(FooBar::Bar(Bar).count::<3>(), 6, "count on Bar");
    assert_eq!(FooBar::Foo(Foo).repeat::<2>(), ["foo"; 2], "repeat on Foo");
    assert_eq!(FooBar::Bar(Bar).repeat::<1>(), ["bar"], "repeat on Bar");
    assert_eq!(FooBar::Foo(Foo).make::<u8>(), "foo 0", "make on Foo");
    assert_eq!(FooBar::Bar(Bar).make::<bool>(), "bar false", "make on Bar");
}

#[cgp_auto_dispatch]
pub trait CanMix {
    /// `T` beside an `impl Trait` argument, which takes no explicit argument.
    fn mix<T: Display>(&self, first: impl Display, second: T) -> String;

    /// `T` beside the early-bound `'a`, which the call leaves to inference.
    fn pick<'a, T>(&self, items: &'a [T]) -> &'a T
    where
        T: 'a;
}

impl CanMix for Foo {
    fn mix<T: Display>(&self, first: impl Display, second: T) -> String {
        format!("foo {first} {second}")
    }

    fn pick<'a, T>(&self, items: &'a [T]) -> &'a T
    where
        T: 'a,
    {
        &items[0]
    }
}

impl CanMix for Bar {
    fn mix<T: Display>(&self, first: impl Display, second: T) -> String {
        format!("bar {first} {second}")
    }

    fn pick<'a, T>(&self, items: &'a [T]) -> &'a T
    where
        T: 'a,
    {
        &items[items.len() - 1]
    }
}

// Concern: the walk names a method's type parameters explicitly, and a call cannot name an
//   `impl Trait` argument's type or a late-bound lifetime.
// Handled: the explicit arguments list the method's type and const parameters only, which Rust
//   accepts beside an `impl Trait` argument, and leave every lifetime to inference.
// Property: for all variants `FooBar::V(p)`, `mix` and `pick` on `FooBar::V(p)` return what they
//   return on `p`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn mixed_method_parameters_reach_the_held_variant() {
    assert_eq!(FooBar::Foo(Foo).mix(1, 'x'), "foo 1 x", "mix on Foo");
    assert_eq!(FooBar::Bar(Bar).mix("a", 2.5), "bar a 2.5", "mix on Bar");
    assert_eq!(*FooBar::Foo(Foo).pick(&[1, 2, 3]), 1, "pick on Foo");
    assert_eq!(*FooBar::Bar(Bar).pick(&[1, 2, 3]), 3, "pick on Bar");
}

#[cgp_auto_dispatch]
#[async_trait]
pub trait CanWait {
    /// `N` appears in no input, through an `async` walk.
    async fn wait<const N: usize>(&self) -> usize;
}

impl CanWait for Foo {
    async fn wait<const N: usize>(&self) -> usize {
        N
    }
}

impl CanWait for Bar {
    async fn wait<const N: usize>(&self) -> usize {
        2 * N
    }
}

// Property: for all variants `FooBar::V(p)` and `N`, awaiting `FooBar::V(p).wait::<N>()` gives
//   what awaiting `p.wait::<N>()` gives, for an `async` method whose `N` no input names.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its call misses the walk's first step, whose
//   future passes `N` on.
#[test]
fn async_method_passes_its_const_parameter_to_the_held_variant() {
    assert_eq!(
        block_on(FooBar::Foo(Foo).wait::<3>()),
        3,
        "the first variant"
    );
    assert_eq!(
        block_on(FooBar::Bar(Bar).wait::<3>()),
        6,
        "the last variant"
    );
}
