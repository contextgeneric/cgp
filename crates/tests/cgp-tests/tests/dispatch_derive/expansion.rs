//! Canonical expansion of `#[derive_dispatch]` on a `#[cgp_component]` trait that dispatches on an
//! argument.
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
