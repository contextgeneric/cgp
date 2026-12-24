//! `#[cgp_auto_dispatch]` on a `&mut self` method with borrowed arguments and a
//! borrowed return, exercising the lifetime handling in the generated walk: the
//! method's own `'a` becomes the walk's `'__a__`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

use super::types::{Bar, Foo, FooBar};

// Shows: the arguments after the receiver passed on by position, with the
// method's `'a` renamed to `'__a__` in the walk.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanCall {
        fn call<'a>(&'a mut self, _a: &'a u64, _b: bool) -> &'a str;
    }

    expand_multi_args_ref(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanCall {
            fn call<'a>(&'a mut self, _a: &'a u64, _b: bool) -> &'a str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__> {
            fn dispatch(
                __arg_0__: __Extractor__,
                __arg_1__: &'__a__ u64,
                __arg_2__: bool,
            ) -> &'__a__ str;
        }
        impl<
            '__a__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ mut __Value__>,
            __Value__: CanCall,
            __Rest__: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(
                __arg_0__: __Extractor__,
                __arg_1__: &'__a__ u64,
                __arg_2__: bool,
            ) -> &'__a__ str {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanCall>::call(__value__, __arg_1__, __arg_2__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanCall__call<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__, __arg_1__, __arg_2__)
                    }
                }
            }
        }
        impl<'__a__, __Extractor__> __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__>
        for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__, _: &'__a__ u64, _: bool) -> &'__a__ str {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanCall for __Variants__
        where
            __Variants__: HasFields + HasExtractorMut,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Variants__ as HasExtractorMut>::ExtractorMut<'__a__>,
            >,
        {
            fn call<'a>(&'a mut self, __arg_1__: &'a u64, __arg_2__: bool) -> &'a str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call<
                    '_,
                    _,
                >>::dispatch(HasExtractorMut::extractor_mut(self), __arg_1__, __arg_2__)
            }
        }
        ")
    }
}

impl CanCall for Foo {
    fn call(&mut self, _a: &u64, _b: bool) -> &str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&mut self, _a: &u64, _b: bool) -> &str {
        "bar"
    }
}

pub trait CheckCanCallFooBar: CanCall {}
impl CheckCanCallFooBar for FooBar {}

// Property: for all variants `FooBar::V(p)` and arguments `a`, `b`,
//   `FooBar::V(p).call(a, b) == p.call(a, b)`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn call_with_borrowed_arguments_returns_the_held_variants_result() {
    assert_eq!(FooBar::Foo(Foo).call(&42, true), "foo", "the first variant");
    assert_eq!(FooBar::Bar(Bar).call(&42, true), "bar", "the last variant");
}
