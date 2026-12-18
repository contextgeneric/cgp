//! Canonical expansions of `#[derive_dispatch]` on a `#[cgp_component]` trait: one that dispatches
//! on an argument, one that dispatches on the receiver, and one whose async method borrows the
//! dispatched argument.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_component.md (Snapshots) for the index
//! of `#[cgp_component]` expansion snapshots, and the knowledge base's
//! cgp/implementation/asts/attributes/derive_dispatch.md for the generated items.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_component;

// Shows: for `CanEncode<T>` with `#[dispatch] value: &T`, one walk trait
// `__Encoder__method__encode` with its `Either` and `Void` impls, and a `UseDispatch` impl bounded
// by `for<'__a__>` the walk over `T::Fields` with `T::ExtractorRef<'__a__>`; the consumer and
// provider traits match the expansion without `#[derive_dispatch]`, with no `#[dispatch]` left.
snapshot_cgp_component! {
    #[cgp_component(Encoder)]
    #[derive_dispatch]
    #[use_type(HasErrorType.Error)]
    pub trait CanEncode<T> {
        fn encode(&self, #[dispatch] value: &T) -> Result<String, Error>;
    }

    expand_encoder(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanEncode<T>: HasErrorType {
            fn encode(&self, value: &T) -> Result<String, <Self as HasErrorType>::Error>;
        }
        impl<__Context__, T> CanEncode<T> for __Context__
        where
            __Context__: HasErrorType,
            __Context__: Encoder<__Context__, T>,
        {
            fn encode(&self, value: &T) -> Result<String, <Self as HasErrorType>::Error> {
                __Context__::encode(self, value)
            }
        }
        ///Provider trait for [`CanEncode`]. A provider imports this trait's component key, [`EncoderComponent`], beside it.
        pub trait Encoder<__Context__, T>: IsProviderFor<EncoderComponent, __Context__, (T)>
        where
            __Context__: HasErrorType,
        {
            fn encode(
                __context__: &__Context__,
                value: &T,
            ) -> Result<String, <__Context__ as HasErrorType>::Error>;
        }
        impl<__Provider__, __Context__, T> Encoder<__Context__, T> for __Provider__
        where
            __Context__: HasErrorType,
            __Provider__: DelegateComponent<EncoderComponent>
                + IsProviderFor<EncoderComponent, __Context__, (T)>,
            <__Provider__ as DelegateComponent<
                EncoderComponent,
            >>::Delegate: Encoder<__Context__, T>,
        {
            fn encode(
                __context__: &__Context__,
                value: &T,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                <__Provider__ as DelegateComponent<
                    EncoderComponent,
                >>::Delegate::encode(__context__, value)
            }
        }
        ///Component marker for [`CanEncode`].
        pub struct EncoderComponent;
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __Encoder__method__encode<'__a__, __Context__, __Inner__, __Extractor__>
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
        > __Encoder__method__encode<'__a__, __Context__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Context__: HasErrorType,
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Inner__: Encoder<__Context__, __Value__>,
            __Rest__: __Encoder__method__encode<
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
                        <__Rest__ as __Encoder__method__encode<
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
        > __Encoder__method__encode<'__a__, __Context__, __Inner__, __Extractor__> for Void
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
        impl<__Context__, T> Encoder<__Context__, T> for UseContext
        where
            __Context__: HasErrorType,
            __Context__: CanEncode<T>,
        {
            fn encode(
                __context__: &__Context__,
                value: &T,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                __Context__::encode(__context__, value)
            }
        }
        impl<__Context__, T> IsProviderFor<EncoderComponent, __Context__, (T)> for UseContext
        where
            __Context__: HasErrorType,
            __Context__: CanEncode<T>,
        {}
        impl<__Context__, T, __Components__, __Path__> Encoder<__Context__, T>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasErrorType,
            __Path__: ConcatPath<PathCons<T, Nil>>,
            __Components__: DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >,
            <__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >>::Delegate: Encoder<__Context__, T>,
        {
            fn encode(
                __context__: &__Context__,
                value: &T,
            ) -> Result<String, <__Context__ as HasErrorType>::Error> {
                <__Components__ as DelegateComponent<
                    <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
                >>::Delegate::encode(__context__, value)
            }
        }
        impl<
            __Context__,
            T,
            __Components__,
            __Path__,
        > IsProviderFor<EncoderComponent, __Context__, (T)>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasErrorType,
            __Path__: ConcatPath<PathCons<T, Nil>>,
            __Components__: DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >,
            <__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >>::Delegate: IsProviderFor<EncoderComponent, __Context__, (T)>
                + Encoder<__Context__, T>,
        {}
        impl<__Context__, T, __Inner__> Encoder<__Context__, T> for UseDispatch<__Inner__>
        where
            __Context__: HasErrorType,
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __Encoder__method__encode<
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
                <<T as HasFields>::Fields as __Encoder__method__encode<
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
            for<'__a__> <T as HasFields>::Fields: __Encoder__method__encode<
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
// extractor from the context.
snapshot_cgp_component! {
    #[cgp_component(AreaCalculator)]
    #[derive_dispatch]
    pub trait HasArea {
        fn area(#[dispatch] &self) -> f64;
    }

    expand_area_calculator(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasArea {
            fn area(&self) -> f64;
        }
        impl<__Context__> HasArea for __Context__
        where
            __Context__: AreaCalculator<__Context__>,
        {
            fn area(&self) -> f64 {
                __Context__::area(self)
            }
        }
        ///Provider trait for [`HasArea`]. A provider imports this trait's component key, [`AreaCalculatorComponent`], beside it.
        pub trait AreaCalculator<
            __Context__,
        >: IsProviderFor<AreaCalculatorComponent, __Context__, ()> {
            fn area(__context__: &__Context__) -> f64;
        }
        impl<__Provider__, __Context__> AreaCalculator<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<AreaCalculatorComponent>
                + IsProviderFor<AreaCalculatorComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                AreaCalculatorComponent,
            >>::Delegate: AreaCalculator<__Context__>,
        {
            fn area(__context__: &__Context__) -> f64 {
                <__Provider__ as DelegateComponent<
                    AreaCalculatorComponent,
                >>::Delegate::area(__context__)
            }
        }
        ///Component marker for [`HasArea`].
        pub struct AreaCalculatorComponent;
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __AreaCalculator__method__area<'__a__, __Inner__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__) -> f64;
        }
        impl<
            '__a__,
            __Inner__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __AreaCalculator__method__area<'__a__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Inner__: AreaCalculator<__Value__>,
            __Rest__: __AreaCalculator__method__area<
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
                        <__Rest__ as __AreaCalculator__method__area<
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
        > __AreaCalculator__method__area<'__a__, __Inner__, __Extractor__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> f64 {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Context__> AreaCalculator<__Context__> for UseContext
        where
            __Context__: HasArea,
        {
            fn area(__context__: &__Context__) -> f64 {
                __Context__::area(__context__)
            }
        }
        impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for UseContext
        where
            __Context__: HasArea,
        {}
        impl<__Context__, __Components__, __Path__> AreaCalculator<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: AreaCalculator<__Context__>,
        {
            fn area(__context__: &__Context__) -> f64 {
                <__Components__ as DelegateComponent<__Path__>>::Delegate::area(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<AreaCalculatorComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<AreaCalculatorComponent, __Context__, ()>
                + AreaCalculator<__Context__>,
        {}
        impl<__Context__, __Inner__> AreaCalculator<__Context__> for UseDispatch<__Inner__>
        where
            __Context__: HasFields + HasExtractorRef,
            for<'__a__> <__Context__ as HasFields>::Fields: __AreaCalculator__method__area<
                '__a__,
                __Inner__,
                <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn area(__arg_0__: &__Context__) -> f64 {
                <<__Context__ as HasFields>::Fields as __AreaCalculator__method__area<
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
            for<'__a__> <__Context__ as HasFields>::Fields: __AreaCalculator__method__area<
                '__a__,
                __Inner__,
                <__Context__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {}
        ");
    }
}

// Shows: for `CanPriceAsync<T>` with an `#[async_trait]` method and `#[dispatch] value: &T`, a
// walk trait `__AsyncPricer__method__price` without a lifetime parameter, whose `Either` impl
// bounds the extractor's value by `Borrow<__Value__>` and passes `Borrow::borrow(&__value__)` to
// `Inner`, and a `UseDispatch` impl bounded `for<'__a__>` over `T::ExtractorRef<'__a__>` that
// awaits the walk's future.
snapshot_cgp_component! {
    #[cgp_component(AsyncPricer)]
    #[derive_dispatch]
    #[async_trait]
    pub trait CanPriceAsync<T> {
        async fn price(&self, #[dispatch] value: &T) -> u32;
    }

    expand_async_pricer(output) {
        insta::assert_snapshot!(output, @"
        #[async_trait]
        pub trait CanPriceAsync<T> {
            async fn price(&self, value: &T) -> u32;
        }
        #[async_trait]
        impl<__Context__, T> CanPriceAsync<T> for __Context__
        where
            __Context__: AsyncPricer<__Context__, T>,
        {
            async fn price(&self, value: &T) -> u32 {
                __Context__::price(self, value).await
            }
        }
        #[async_trait]
        ///Provider trait for [`CanPriceAsync`]. A provider imports this trait's component key, [`AsyncPricerComponent`], beside it.
        pub trait AsyncPricer<
            __Context__,
            T,
        >: IsProviderFor<AsyncPricerComponent, __Context__, (T)> {
            async fn price(__context__: &__Context__, value: &T) -> u32;
        }
        #[async_trait]
        impl<__Provider__, __Context__, T> AsyncPricer<__Context__, T> for __Provider__
        where
            __Provider__: DelegateComponent<AsyncPricerComponent>
                + IsProviderFor<AsyncPricerComponent, __Context__, (T)>,
            <__Provider__ as DelegateComponent<
                AsyncPricerComponent,
            >>::Delegate: AsyncPricer<__Context__, T>,
        {
            async fn price(__context__: &__Context__, value: &T) -> u32 {
                <__Provider__ as DelegateComponent<
                    AsyncPricerComponent,
                >>::Delegate::price(__context__, value)
                    .await
            }
        }
        ///Component marker for [`CanPriceAsync`].
        pub struct AsyncPricerComponent;
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __AsyncPricer__method__price<__Context__, __Inner__, __Extractor__> {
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
        > __AsyncPricer__method__price<__Context__, __Inner__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Extractor__: ExtractField<__Tag__>,
            <__Extractor__ as ExtractField<__Tag__>>::Value: ::core::borrow::Borrow<__Value__>,
            __Inner__: AsyncPricer<__Context__, __Value__>,
            __Rest__: __AsyncPricer__method__price<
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
                            <__Rest__ as __AsyncPricer__method__price<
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
        > __AsyncPricer__method__price<__Context__, __Inner__, __Extractor__> for Void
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
        impl<__Context__, T> AsyncPricer<__Context__, T> for UseContext
        where
            __Context__: CanPriceAsync<T>,
        {
            async fn price(__context__: &__Context__, value: &T) -> u32 {
                __Context__::price(__context__, value).await
            }
        }
        impl<__Context__, T> IsProviderFor<AsyncPricerComponent, __Context__, (T)> for UseContext
        where
            __Context__: CanPriceAsync<T>,
        {}
        #[async_trait]
        impl<__Context__, T, __Components__, __Path__> AsyncPricer<__Context__, T>
        for RedirectLookup<__Components__, __Path__>
        where
            __Path__: ConcatPath<PathCons<T, Nil>>,
            __Components__: DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >,
            <__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >>::Delegate: AsyncPricer<__Context__, T>,
        {
            async fn price(__context__: &__Context__, value: &T) -> u32 {
                <__Components__ as DelegateComponent<
                    <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
                >>::Delegate::price(__context__, value)
                    .await
            }
        }
        impl<
            __Context__,
            T,
            __Components__,
            __Path__,
        > IsProviderFor<AsyncPricerComponent, __Context__, (T)>
        for RedirectLookup<__Components__, __Path__>
        where
            __Path__: ConcatPath<PathCons<T, Nil>>,
            __Components__: DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >,
            <__Components__ as DelegateComponent<
                <__Path__ as ConcatPath<PathCons<T, Nil>>>::Output,
            >>::Delegate: IsProviderFor<AsyncPricerComponent, __Context__, (T)>
                + AsyncPricer<__Context__, T>,
        {}
        #[async_trait]
        impl<__Context__, T, __Inner__> AsyncPricer<__Context__, T> for UseDispatch<__Inner__>
        where
            T: HasFields + HasExtractorRef,
            for<'__a__> <T as HasFields>::Fields: __AsyncPricer__method__price<
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            async fn price(__arg_0__: &__Context__, __arg_1__: &T) -> u32 {
                <<T as HasFields>::Fields as __AsyncPricer__method__price<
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
            for<'__a__> <T as HasFields>::Fields: __AsyncPricer__method__price<
                __Context__,
                __Inner__,
                <T as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {}
        ");
    }
}
