//! `#[cgp_auto_dispatch]` on a `&self` method whose return borrow is written
//! with an *explicit* lifetime (`fn call<'a>(&'a self) -> &'a str`).
//!
//! Companion to `self_ref_return_implicit_ref`, which writes the
//! same shape with an elided lifetime.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

use super::types::{Bar, Foo, FooBar};

// Shows: the method's lifetime on the receiver and the return renamed to the
// walk's `'__a__`, with the blanket impl keeping the trait's `'a`.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanCall {
        fn call<'a>(&'a self) -> &'a str;
    }

    expand_explicit_return_lifetime(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanCall {
            fn call<'a>(&'a self) -> &'a str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__) -> &'__a__ str;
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
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: CanCall,
            __Rest__: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> &'__a__ str {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanCall>::call(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanCall__call<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<'__a__, __Extractor__> __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__>
        for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> &'__a__ str {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanCall for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn call<'a>(&'a self) -> &'a str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call<
                    '_,
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(self))
            }
        }
        ")
    }
}

impl CanCall for Foo {
    fn call(&self) -> &str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&self) -> &str {
        "bar"
    }
}

pub trait CheckCanCallFooBar: CanCall {}
impl CheckCanCallFooBar for FooBar {}

// Property: for all variants `FooBar::V(p)`, `FooBar::V(p).call() == p.call()`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn explicit_return_lifetime_call_returns_the_held_variants_result() {
    assert_eq!(FooBar::Foo(Foo).call(), "foo", "the first variant");
    assert_eq!(FooBar::Bar(Bar).call(), "bar", "the last variant");
}
