//! Canonical expansion of `#[cgp_type]` for a simple abstract-type trait.
//!
//! `#[cgp_type]` is the dedicated macro for an abstract-type component: like
//! `#[cgp_component]` it emits the consumer trait, the provider trait (here the
//! provider name defaults to the type name plus `TypeProvider`), the `…Component`
//! marker, and the routing blanket impls. The macro *additionally* emits the
//! `UseType<T>` blanket impl (and the `WithProvider` bridge), which lets a context
//! fix the abstract type by wiring the component to `UseType<Concrete>`.
//! This is the reference snapshot for that expansion; other files reuse
//! `#[cgp_type]` plainly.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md and
//! cgp-knowledge-base/cgp/concepts/abstract-types.md.

use cgp_macro_test_util::snapshot_cgp_type;

// Shows: the marker in a private module that is named after the consumer trait, its short name in a
// public module inside, which is named after the provider trait, the re-exports of the marker and
// of the public module beside the trait, and one impl of `IsTypeComponent`, over the short name.
snapshot_cgp_type! {
    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    expand_has_scalar_type(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasScalarType {
            type Scalar;
        }
        impl<__Context__> HasScalarType for __Context__
        where
            __Context__: ScalarTypeProvider<__Context__>,
        {
            type Scalar = <__Context__ as ScalarTypeProvider<__Context__>>::Scalar;
        }
        ///Provider trait for [`HasScalarType`]. A provider imports this trait's component key, [`ScalarTypeProviderComponent`], beside it.
        pub trait ScalarTypeProvider<
            __Context__,
        >: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()> {
            type Scalar;
        }
        impl<__Provider__, __Context__> ScalarTypeProvider<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<ScalarTypeProviderComponent>
                + IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                ScalarTypeProviderComponent,
            >>::Delegate: ScalarTypeProvider<__Context__>,
        {
            type Scalar = <<__Provider__ as DelegateComponent<
                ScalarTypeProviderComponent,
            >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
        }
        mod __has_scalar_type {
            ///Component marker for [`HasScalarType`](super::HasScalarType).
            pub struct ScalarTypeProviderComponent;
            ///The short name of the key of [`HasScalarType`](super::HasScalarType), for a `type` statement.
            pub mod scalar_type_provider {
                ///The short name of [`ScalarTypeProviderComponent`](super::ScalarTypeProviderComponent), for a `type` statement.
                pub type Scalar = super::ScalarTypeProviderComponent;
            }
        }
        pub use __has_scalar_type::ScalarTypeProviderComponent;
        pub use __has_scalar_type::scalar_type_provider;
        impl IsTypeComponent for scalar_type_provider::Scalar {}
        impl<__Context__> ScalarTypeProvider<__Context__> for UseContext
        where
            __Context__: HasScalarType,
        {
            type Scalar = <__Context__ as HasScalarType>::Scalar;
        }
        impl<__Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        for UseContext
        where
            __Context__: HasScalarType,
        {}
        impl<__Context__, __Components__, __Path__> ScalarTypeProvider<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: ScalarTypeProvider<__Context__>,
        {
            type Scalar = <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as ScalarTypeProvider<__Context__>>::Scalar;
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
                + ScalarTypeProvider<__Context__>,
        {}
        impl<__Type__, __Context__> ScalarTypeProvider<__Context__> for UseType<__Type__> {
            type Scalar = __Type__;
        }
        impl<__Type__, __Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        for UseType<__Type__> {}
        impl<__Provider__, __Type__, __Context__> ScalarTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
            __Provider__: TypeProvider<
                __Context__,
                ScalarTypeProviderComponent,
                Type = __Type__,
            >,
        {
            type Scalar = __Type__;
        }
        impl<
            __Provider__,
            __Type__,
            __Context__,
        > IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        for WithProvider<__Provider__>
        where
            __Provider__: TypeProvider<
                __Context__,
                ScalarTypeProviderComponent,
                Type = __Type__,
            >,
        {}
        ")
    }
}
