//! `#[cgp_type]` where the abstract type is bounded by *another* abstract-type
//! component (`type Types: HasScalarType`).
//!
//! This variant shows the bound propagating onto the generated `UseType<__Type__>`
//! and `WithProvider` impls as `where __Type__: HasScalarType`, so a context may only
//! wire a concrete `Types` that itself implements `HasScalarType`. The prerequisite
//! `HasScalarType` is written with a plain `#[cgp_type]` (its simple expansion is
//! pinned in `cgp_type_macro`).
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md and
//! cgp-knowledge-base/cgp/concepts/abstract-types.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_type;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

// Shows: the bound `HasScalarType` on the type of both traits, and as `__Type__: HasScalarType` on
// the impls for `UseType` and `WithProvider`.
snapshot_cgp_type! {
    #[cgp_type]
    pub trait HasTypes {
        type Types: HasScalarType;
    }

    expand_has_types(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasTypes {
            type Types: HasScalarType;
        }
        impl<__Context__> HasTypes for __Context__
        where
            __Context__: TypesTypeProvider<__Context__>,
        {
            type Types = <__Context__ as TypesTypeProvider<__Context__>>::Types;
        }
        ///Provider trait for [`HasTypes`]. A provider imports this trait's component key, [`TypesTypeProviderComponent`], beside it.
        pub trait TypesTypeProvider<
            __Context__,
        >: IsProviderFor<TypesTypeProviderComponent, __Context__, ()> {
            type Types: HasScalarType;
        }
        impl<__Provider__, __Context__> TypesTypeProvider<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<TypesTypeProviderComponent>
                + IsProviderFor<TypesTypeProviderComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                TypesTypeProviderComponent,
            >>::Delegate: TypesTypeProvider<__Context__>,
        {
            type Types = <<__Provider__ as DelegateComponent<
                TypesTypeProviderComponent,
            >>::Delegate as TypesTypeProvider<__Context__>>::Types;
        }
        mod __has_types {
            ///Component marker for [`HasTypes`](super::HasTypes).
            pub struct TypesTypeProviderComponent;
            ///The short name of the key of [`HasTypes`](super::HasTypes), for a `type` statement.
            pub mod types_type_provider {
                ///The short name of [`TypesTypeProviderComponent`](super::TypesTypeProviderComponent), for a `type` statement.
                pub type Types = super::TypesTypeProviderComponent;
            }
        }
        pub use __has_types::TypesTypeProviderComponent;
        pub use __has_types::types_type_provider;
        impl IsTypeComponent for types_type_provider::Types {}
        impl<__Context__> TypesTypeProvider<__Context__> for UseContext
        where
            __Context__: HasTypes,
        {
            type Types = <__Context__ as HasTypes>::Types;
        }
        impl<__Context__> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
        for UseContext
        where
            __Context__: HasTypes,
        {}
        impl<__Context__, __Components__, __Path__> TypesTypeProvider<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: TypesTypeProvider<__Context__>,
        {
            type Types = <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as TypesTypeProvider<__Context__>>::Types;
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
                + TypesTypeProvider<__Context__>,
        {}
        impl<__Type__, __Context__> TypesTypeProvider<__Context__> for UseType<__Type__>
        where
            __Type__: HasScalarType,
        {
            type Types = __Type__;
        }
        impl<__Type__, __Context__> IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
        for UseType<__Type__>
        where
            __Type__: HasScalarType,
        {}
        impl<__Provider__, __Type__, __Context__> TypesTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
            __Type__: HasScalarType,
            __Provider__: TypeProvider<__Context__, TypesTypeProviderComponent, Type = __Type__>,
        {
            type Types = __Type__;
        }
        impl<
            __Provider__,
            __Type__,
            __Context__,
        > IsProviderFor<TypesTypeProviderComponent, __Context__, ()>
        for WithProvider<__Provider__>
        where
            __Type__: HasScalarType,
            __Provider__: TypeProvider<__Context__, TypesTypeProviderComponent, Type = __Type__>,
        {}
        ")
    }
}
