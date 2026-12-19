//! `#[cgp_auto_dispatch]` on a generic trait (`CanCall<T>`), where the per-variant
//! impls may add their own bounds on `T` (here `Foo` requires `T: Display`), and on a
//! trait with a lifetime and a const parameter (`CanScale<'a, N>`), and on a trait whose
//! parameters have defaults (`CanCount<T = u8, N = 1>`).
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use core::fmt::Display;

use cgp::prelude::cgp_auto_dispatch;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

use super::types::{Bar, Foo, FooBar};

// Shows: the trait's parameter `T` as each walk's parameter, a borrowed and an owned
// receiver in one blanket impl, and an owned receiver whose return borrows an argument.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanCall<T> {
        fn call_a(&self, _a: u64, _b: &T) -> String;

        fn call_b(self, _a: u64, b: &mut T) -> &str;
    }

    expand_generic_trait(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanCall<T> {
            fn call_a(&self, _a: u64, _b: &T) -> String;
            fn call_b(self, _a: u64, b: &mut T) -> &str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call_a<'__a__, T, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: u64, __arg_2__: &T) -> String;
        }
        impl<
            '__a__,
            T,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanCall__call_a<'__a__, T, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: CanCall<T>,
            __Rest__: __CgpDispatchWalk__CanCall__call_a<
                '__a__,
                T,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: u64, __arg_2__: &T) -> String {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanCall<T>>::call_a(__value__, __arg_1__, __arg_2__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanCall__call_a<
                            '__a__,
                            T,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__, __arg_1__, __arg_2__)
                    }
                }
            }
        }
        impl<
            '__a__,
            T,
            __Extractor__,
        > __CgpDispatchWalk__CanCall__call_a<'__a__, T, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__, _: u64, _: &T) -> String {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call_b<T, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: u64, __arg_2__: &mut T) -> &str;
        }
        impl<
            T,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanCall__call_b<T, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Extractor__: ExtractField<__Tag__, Value = __Value__>,
            __Value__: CanCall<T>,
            __Rest__: __CgpDispatchWalk__CanCall__call_b<
                T,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: u64, __arg_2__: &mut T) -> &str {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanCall<T>>::call_b(__value__, __arg_1__, __arg_2__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanCall__call_b<
                            T,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__, __arg_1__, __arg_2__)
                    }
                }
            }
        }
        impl<T, __Extractor__> __CgpDispatchWalk__CanCall__call_b<T, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__, _: u64, _: &mut T) -> &str {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__, T> CanCall<T> for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef + HasExtractor,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call_a<
                '__a__,
                T,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
            <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call_b<
                T,
                <__Variants__ as HasExtractor>::Extractor,
            >,
        {
            fn call_a(&self, __arg_1__: u64, __arg_2__: &T) -> String {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call_a<
                    '_,
                    T,
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(self), __arg_1__, __arg_2__)
            }
            fn call_b(self, __arg_1__: u64, __arg_2__: &mut T) -> &str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call_b<
                    T,
                    _,
                >>::dispatch(HasExtractor::to_extractor(self), __arg_1__, __arg_2__)
            }
        }
        ")
    }
}

impl<T: Display> CanCall<T> for Foo {
    fn call_a(&self, _a: u64, b: &T) -> String {
        format!("foo-{}", b)
    }

    fn call_b(self, _a: u64, _b: &mut T) -> &str {
        "foo"
    }
}

impl<T> CanCall<T> for Bar {
    fn call_a(&self, _a: u64, _b: &T) -> String {
        "bar".to_owned()
    }

    fn call_b(self, _a: u64, _b: &mut T) -> &str {
        "bar"
    }
}

pub trait CheckCanCallFooBar: CanCall<String> {}
impl CheckCanCallFooBar for FooBar {}

// Property: for all `T` and variants `FooBar::V(p)` whose payloads implement
//   `CanCall<T>`, each method on `FooBar::V(p)` returns what it returns on `p`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn generic_trait_calls_return_the_held_variants_result() {
    assert_eq!(
        FooBar::Foo(Foo).call_a(42, &"extra"),
        "foo-extra",
        "call_a on Foo"
    );
    assert_eq!(
        FooBar::Bar(Bar).call_a(42, &"extra"),
        "bar",
        "call_a on Bar"
    );
    assert_eq!(FooBar::Foo(Foo).call_b(42, &mut 1), "foo", "call_b on Foo");
    assert_eq!(FooBar::Bar(Bar).call_b(42, &mut 1), "bar", "call_b on Bar");
}

#[cgp_auto_dispatch]
pub trait CanScale<'a, const N: usize> {
    fn scale(&self, label: &'a str) -> (usize, &'a str);
}

impl<'a, const N: usize> CanScale<'a, N> for Foo {
    fn scale(&self, label: &'a str) -> (usize, &'a str) {
        (N, label)
    }
}

impl<'a, const N: usize> CanScale<'a, N> for Bar {
    fn scale(&self, label: &'a str) -> (usize, &'a str) {
        (N * 2, label)
    }
}

// Property: for all `N` and variants `FooBar::V(p)` whose payloads implement `CanScale<'a, N>`,
//   `FooBar::V(p).scale(l) == p.scale(l)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, as above.
// Reaches: `Bar` is `FooBar`'s second variant, so its call misses the walk's first step.
//   `Foo` and `Bar` give different results, so a call that reaches the wrong payload fails.
#[test]
fn trait_const_parameter_reaches_the_held_variant() {
    assert_eq!(
        CanScale::<3>::scale(&FooBar::Foo(Foo), "x"),
        (3, "x"),
        "scale on Foo"
    );
    assert_eq!(
        CanScale::<3>::scale(&FooBar::Bar(Bar), "y"),
        (6, "y"),
        "scale on Bar"
    );
}

#[cgp_auto_dispatch]
pub trait CanCount<T = u8, const N: usize = 1> {
    fn count(&self) -> usize;
}

impl<T, const N: usize> CanCount<T, N> for Foo {
    fn count(&self) -> usize {
        N
    }
}

impl<T, const N: usize> CanCount<T, N> for Bar {
    fn count(&self) -> usize {
        N * 3
    }
}

// Property: for all `T`, `N`, and variants `FooBar::V(p)` whose payloads implement
//   `CanCount<T, N>`, `FooBar::V(p).count() == p.count()`, including at the trait's defaults.
// Concern: the blanket impl takes the trait's generics, and an impl's generics reject
//   defaults such as `T = u8`.
// Handled: the impl that starts the walk drops each parameter's default, which stays on the
//   trait.
// Reaches: `Bar` is `FooBar`'s second variant, and its result differs from `Foo`'s.
#[test]
fn defaulted_trait_parameters_reach_the_held_variant() {
    assert_eq!(
        <FooBar as CanCount>::count(&FooBar::Bar(Bar)),
        3,
        "count on Bar at the defaults"
    );
    assert_eq!(
        CanCount::<String, 2>::count(&FooBar::Foo(Foo)),
        2,
        "count on Foo at explicit arguments"
    );
}
