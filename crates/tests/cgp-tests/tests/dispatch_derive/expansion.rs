//! Canonical expansions of `#[derive_dispatch]` on a `#[cgp_component]` trait: one that dispatches
//! on an argument, one that dispatches on the receiver, and one whose async method borrows the
//! dispatched argument. Each snapshot pins only the dispatch items through the `only: [...]` view:
//! the walk traits with their impls, and the `UseDispatch` impls. `#[cgp_component]`'s other
//! snapshots pin the component's own items, and `cgp-macro-tests`'
//! `dispatch_desugar/stripped_trait.rs` the trait without its markers.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_component.md (Snapshots) for the index
//! of `#[cgp_component]` expansion snapshots, the knowledge base's
//! cgp/implementation/asts/dispatch.md for the walk items, and
//! cgp/implementation/asts/attributes/derive_dispatch.md for the `UseDispatch` impl around them.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_component;

// Shows: for `CanEncode<T>` with `#[dispatch] value: &T`, one walk trait
// `__CgpDispatchWalk__Encoder__encode` with its `Either` and `Void` impls, and a `UseDispatch`
// impl bounded by `for<'__a__>` the walk over `T::Fields` with `T::ExtractorRef<'__a__>`, with
// its `IsProviderFor` impl under the same bounds.
snapshot_cgp_component! {
    #[cgp_component(Encoder)]
    #[derive_dispatch]
    #[use_type(HasErrorType.Error)]
    pub trait CanEncode<T> {
        fn encode(&self, #[dispatch] value: &T) -> Result<String, Error>;
    }

    expand_encoder(output, only: ["__CgpDispatch", "UseDispatch"]) {
        insta::assert_snapshot!(output, @"
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__Encoder__encode<
            '__a__,
            __Context__,
            __Inner__,
            __Extractor__,
        >
        where
            __Context__: HasErrorType,
        {
            fn dispatch(
                __arg_0__: &__Context__,
                __arg_1__: __Extractor__,
            ) -> Result<String, <__Context__ as HasErrorType>::Error>;
        }
        impl<
            '__a__,
            __Context__,
            __Inner__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Context__: HasErrorType,
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Inner__: Encoder<__Context__, __Value__>,
            __Rest__: __CgpDispatchWalk__Encoder__encode<
                '__a__,
                __Context__,
                __Inner__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(
                __arg_0__: &__Context__,
                __arg_1__: __Extractor__,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                match ExtractField::extract_field(
                    __arg_1__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Inner__ as Encoder<
                            __Context__,
                            __Value__,
                        >>::encode(__arg_0__, __value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__Encoder__encode<
                            '__a__,
                            __Context__,
                            __Inner__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__arg_0__, __remainder__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __Context__,
            __Inner__,
            __Extractor__,
        > __CgpDispatchWalk__Encoder__encode<'__a__, __Context__, __Inner__, __Extractor__>
        for Void
        where
            __Context__: HasErrorType,
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(
                _: &__Context__,
                __arg_1__: __Extractor__,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                FinalizeExtract::finalize_extract(__arg_1__)
            }
        }
        impl<__Context__, T, __Inner__> Encoder<__Context__, T> for UseDispatch<__Inner__>
        where
            __Context__: HasErrorType,
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
                '__a__,
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn encode(
                __arg_0__: &__Context__,
                __arg_1__: &T,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                <<T as HasFields>::Fields as __CgpDispatchWalk__Encoder__encode<
                    '_,
                    __Context__,
                    __Inner__,
                    _,
                >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
            }
        }
        impl<__Context__, T, __Inner__> IsProviderFor<EncoderComponent, __Context__, (T)>
        for UseDispatch<__Inner__>
        where
            __Context__: HasErrorType,
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__Encoder__encode<
                '__a__,
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {}
        ");
    }
}

// Shows: for `HasArea` with `#[dispatch] &self`, a walk without a context argument whose `Either`
// impl calls `Inner` with the payload as the context, and a `UseDispatch` impl that reads the
// extractor from the context, with its `IsProviderFor` impl under the same bounds.
snapshot_cgp_component! {
    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait HasArea {
        fn area(#[dispatch] &self) -> f64;
    }

    expand_area_calculator(output, only: ["__CgpDispatch", "UseDispatch"]) {
        insta::assert_snapshot!(output, @"
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__) -> f64;
        }
        impl<
            '__a__,
            __Inner__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Inner__: AreaCalculator<__Value__>,
            __Rest__: __CgpDispatchWalk__AreaCalculator__area<
                '__a__,
                __Inner__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> f64 {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Inner__ as AreaCalculator<__Value__>>::area(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__AreaCalculator__area<
                            '__a__,
                            __Inner__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __Inner__,
            __Extractor__,
        > __CgpDispatchWalk__AreaCalculator__area<'__a__, __Inner__, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> f64 {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Context__, __Inner__> AreaCalculator<__Context__> for UseDispatch<__Inner__>
        where
            __Context__: HasFields + HasExtractorRef,
            for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__AreaCalculator__area<
                '__a__,
                __Inner__,
                <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn area(__arg_0__: &__Context__) -> f64 {
                <<__Context__ as HasFields>::Fields as __CgpDispatchWalk__AreaCalculator__area<
                    '_,
                    __Inner__,
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(__arg_0__))
            }
        }
        impl<__Context__, __Inner__> IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        for UseDispatch<__Inner__>
        where
            __Context__: HasFields + HasExtractorRef,
            for<'__a__> <__Context__ as HasFields>::Fields: __CgpDispatchWalk__AreaCalculator__area<
                '__a__,
                __Inner__,
                <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {}
        ");
    }
}

// Shows: for `CanPriceAsync<T>` with an `#[async_trait]` method and `#[dispatch] value: &T`, a
// walk trait `__CgpDispatchWalk__AsyncPricer__price` without a lifetime parameter, whose `Either`
// impl bounds the extractor's value by `Borrow<__Value__>` and passes `Borrow::borrow(&__value__)`
// to `Inner`, and a `UseDispatch` impl bounded `for<'__a__>` over `T::ExtractorRef<'__a__>` that
// awaits the walk's future, with its `IsProviderFor` impl under the same bounds.
snapshot_cgp_component! {
    #[cgp_component(AsyncPricer)]
    #[derive_dispatch]
    #[async_trait]
    pub trait CanPriceAsync<T> {
        async fn price(&self, #[dispatch] value: &T) -> u32;
    }

    expand_async_pricer(output, only: ["__CgpDispatch", "UseDispatch"]) {
        insta::assert_snapshot!(output, @"
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__AsyncPricer__price<__Context__, __Inner__, __Extractor__> {
            fn dispatch(
                __arg_0__: &__Context__,
                __arg_1__: __Extractor__,
            ) -> impl ::core::future::Future<Output = u32>;
        }
        impl<
            __Context__,
            __Inner__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__AsyncPricer__price<__Context__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Extractor__: ExtractField<__Tag__>,
            <__Extractor__ as ExtractField<__Tag__>>::Value: ::core::borrow::Borrow<__Value__>,
            __Inner__: AsyncPricer<__Context__, __Value__>,
            __Rest__: __CgpDispatchWalk__AsyncPricer__price<
                __Context__,
                __Inner__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(
                __arg_0__: &__Context__,
                __arg_1__: __Extractor__,
            ) -> impl ::core::future::Future<Output = u32> {
                async move {
                    match ExtractField::extract_field(
                        __arg_1__,
                        ::core::marker::PhantomData::<__Tag__>,
                    ) {
                        ::core::result::Result::Ok(__value__) => {
                            <__Inner__ as AsyncPricer<
                                __Context__,
                                __Value__,
                            >>::price(
                                    __arg_0__,
                                    ::core::borrow::Borrow::<__Value__>::borrow(&__value__),
                                )
                                .await
                        }
                        ::core::result::Result::Err(__remainder__) => {
                            <__Rest__ as __CgpDispatchWalk__AsyncPricer__price<
                                __Context__,
                                __Inner__,
                                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                            >>::dispatch(__arg_0__, __remainder__)
                                .await
                        }
                    }
                }
            }
        }
        impl<
            __Context__,
            __Inner__,
            __Extractor__,
        > __CgpDispatchWalk__AsyncPricer__price<__Context__, __Inner__, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(
                _: &__Context__,
                __arg_1__: __Extractor__,
            ) -> impl ::core::future::Future<Output = u32> {
                async move { FinalizeExtract::finalize_extract(__arg_1__) }
            }
        }
        #[async_trait]
        impl<__Context__, T, __Inner__> AsyncPricer<__Context__, T> for UseDispatch<__Inner__>
        where
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__AsyncPricer__price<
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            async fn price(__arg_0__: &__Context__, __arg_1__: &T) -> u32 {
                <<T as HasFields>::Fields as __CgpDispatchWalk__AsyncPricer__price<
                    __Context__,
                    __Inner__,
                    _,
                >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
                    .await
            }
        }
        impl<__Context__, T, __Inner__> IsProviderFor<AsyncPricerComponent, __Context__, (T)>
        for UseDispatch<__Inner__>
        where
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __CgpDispatchWalk__AsyncPricer__price<
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {}
        ");
    }
}
