//! `#[cgp_auto_dispatch]` combined with `#[async_trait]`: a `&self` async
//! method, dispatched over `FooBar`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;
use futures::executor::block_on;

use super::types::{Bar, Foo, FooBar};

// Shows: an async walk without `'__a__`, returning a future and reading the payload
// through `Borrow`, and a blanket impl whose `async fn` awaits it.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    #[async_trait]
    pub trait CanCall {
        async fn call(&self) -> &'static str;
    }

    expand_async_self_ref_only(output) {
        insta::assert_snapshot!(output, @"
        #[async_trait]
        pub trait CanCall {
            async fn call(&self) -> &'static str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call<__Extractor__> {
            fn dispatch(
                __arg_0__: __Extractor__,
            ) -> impl ::core::future::Future<Output = &'static str>;
        }
        impl<
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanCall__call<__Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Extractor__: ExtractField<__Tag__>,
            <__Extractor__ as ExtractField<__Tag__>>::Value: ::core::borrow::Borrow<__Value__>,
            __Value__: CanCall,
            __Rest__: __CgpDispatchWalk__CanCall__call<
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(
                __arg_0__: __Extractor__,
            ) -> impl ::core::future::Future<Output = &'static str> {
                async move {
                    match ExtractField::extract_field(
                        __arg_0__,
                        ::core::marker::PhantomData::<__Tag__>,
                    ) {
                        ::core::result::Result::Ok(__value__) => {
                            <__Value__ as CanCall>::call(
                                    ::core::borrow::Borrow::<__Value__>::borrow(&__value__),
                                )
                                .await
                        }
                        ::core::result::Result::Err(__remainder__) => {
                            <__Rest__ as __CgpDispatchWalk__CanCall__call<
                                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                            >>::dispatch(__remainder__)
                                .await
                        }
                    }
                }
            }
        }
        impl<__Extractor__> __CgpDispatchWalk__CanCall__call<__Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(
                __arg_0__: __Extractor__,
            ) -> impl ::core::future::Future<Output = &'static str> {
                async move { FinalizeExtract::finalize_extract(__arg_0__) }
            }
        }
        impl<__Variants__> CanCall for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call<
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            async fn call(&self) -> &'static str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call<
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(self))
                    .await
            }
        }
        ")
    }
}

impl CanCall for Foo {
    async fn call(&self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    async fn call(&self) -> &'static str {
        "bar"
    }
}

pub trait CheckCanCallFooBar: CanCall {}
impl CheckCanCallFooBar for FooBar {}

// Property: for all variants `FooBar::V(p)`, `FooBar::V(p).call().await == p.call().await`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn async_call_returns_the_held_variants_result() {
    assert_eq!(
        block_on(FooBar::Foo(Foo).call()),
        "foo",
        "the first variant"
    );
    assert_eq!(block_on(FooBar::Bar(Bar).call()), "bar", "the last variant");
}
