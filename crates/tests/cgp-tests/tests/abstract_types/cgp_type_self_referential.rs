//! `#[cgp_type]` where the abstract type carries a *self-referential* bound
//! (`type Scalar: Mul<Output = Self::Scalar> + Clone`).
//!
//! This is a distinct `#[cgp_type]` expansion variant: the bound is threaded onto
//! the provider trait's associated type and, notably, onto the generated
//! `UseType<__Type__>` and `WithProvider` impls as a `where __Type__: Mul<Output =
//! __Type__> + Clone` clause (with `Self::Scalar` rewritten to the free `__Type__`
//! parameter). The `delegate_components!` wiring and its check are incidental
//! scaffolding and use the plain macros.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md and
//! cgp-knowledge-base/cgp/concepts/abstract-types.md.

use core::ops::Mul;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_type;

// Shows: on the impls for `UseType` and `WithProvider`, the bound of the type over `__Type__`,
// which stands in place of `Self::Scalar` too.
snapshot_cgp_type! {
    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Mul<Output = Self::Scalar> + Clone;
    }

    expand_has_scalar_type(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasScalarType {
            type Scalar: Mul<Output = Self::Scalar> + Clone;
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
            type Scalar: Mul<Output = Self::Scalar> + Clone;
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
        impl<__Type__, __Context__> ScalarTypeProvider<__Context__> for UseType<__Type__>
        where
            __Type__: Mul<Output = __Type__> + Clone,
        {
            type Scalar = __Type__;
        }
        impl<__Type__, __Context__> IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
        for UseType<__Type__>
        where
            __Type__: Mul<Output = __Type__> + Clone,
        {}
        impl<__Provider__, __Type__, __Context__> ScalarTypeProvider<__Context__>
        for WithProvider<__Provider__>
        where
            __Type__: Mul<Output = __Type__> + Clone,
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
            __Type__: Mul<Output = __Type__> + Clone,
            __Provider__: TypeProvider<
                __Context__,
                ScalarTypeProviderComponent,
                Type = __Type__,
            >,
        {}
        ")
    }
}

pub struct App;

delegate_components! {
    App {
        ScalarTypeProviderComponent:
            UseType<f64>,
    }
}

check_components! {
    App {
        ScalarTypeProviderComponent,
    }
}
