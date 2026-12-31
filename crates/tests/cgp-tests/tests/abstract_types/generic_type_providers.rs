//! Abstract types answered by the providers that are not written for one component: `WithType`,
//! `WithDelegatedType`, `UseDelegatedType`, `UseDelegate`, and an `open` entry on `HasType`, and
//! `WithContext`, which reads a component's type from the context's own `HasType`.
//!
//! A `#[cgp_type]` component reaches the first two and the last through its `WithProvider` impl,
//! with a bound on its type and without one.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md and
//! cgp-knowledge-base/cgp/reference/components/has_type.md.

use core::any::TypeId;

use cgp::core::component::WithContext;
use cgp::core::types::{
    TypeOf, TypeProviderComponent, UseDelegatedType, WithDelegatedType, WithType,
};
use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Clone + PartialEq<Self::Scalar>;
}

#[cgp_type]
pub trait HasUnitType {
    type Unit;
}

/// A marker for `HasType` alone, without a component of its own.
pub struct Label;

pub struct FixedApp;

delegate_components! {
    FixedApp {
        ScalarTypeProviderComponent: WithType<u8>,
        UnitTypeProviderComponent: WithType<u16>,
    }
}

pub struct TableApp;

delegate_components! {
    TableApp {
        [
            ScalarTypeProviderComponent,
            UnitTypeProviderComponent,
        ]:
            WithDelegatedType<new AppTypes {
                ScalarTypeProviderComponent: u32,
                UnitTypeProviderComponent: u64,
            }>,
    }
}

pub struct ContextApp;

delegate_components! {
    ContextApp {
        open TypeProviderComponent;

        @TypeProviderComponent.Label: UseType<String>,
        @TypeProviderComponent.ScalarTypeProviderComponent: UseType<i8>,
        @TypeProviderComponent.UnitTypeProviderComponent: UseType<i16>,

        [
            ScalarTypeProviderComponent,
            UnitTypeProviderComponent,
        ]:
            WithContext,
    }
}

pub struct TypeTableApp;

delegate_components! {
    TypeTableApp {
        TypeProviderComponent: UseDelegatedType<new LabelTypes {
            Label: i32,
        }>,
    }
}

pub struct ProviderTableApp;

delegate_components! {
    ProviderTableApp {
        TypeProviderComponent: UseDelegate<new LabelTypeProviders {
            Label: UseType<i64>,
        }>,
    }
}

check_components! {
    FixedApp {
        ScalarTypeProviderComponent,
        UnitTypeProviderComponent,
    }

    TableApp {
        ScalarTypeProviderComponent,
        UnitTypeProviderComponent,
    }

    ContextApp {
        ScalarTypeProviderComponent,
        UnitTypeProviderComponent,
    }
}

fn check_same_type<Actual: 'static, Expected: 'static>() {
    assert_eq!(TypeId::of::<Actual>(), TypeId::of::<Expected>());
}

// Property: for each generic type provider, a component's type is the one that the provider's
// parameter, its table, or the context's `HasType` gives for the component's marker.
#[test]
fn a_component_has_the_type_that_its_provider_names() {
    check_same_type::<<FixedApp as HasScalarType>::Scalar, u8>();
    check_same_type::<<FixedApp as HasUnitType>::Unit, u16>();

    check_same_type::<<TableApp as HasScalarType>::Scalar, u32>();
    check_same_type::<<TableApp as HasUnitType>::Unit, u64>();

    check_same_type::<<ContextApp as HasScalarType>::Scalar, i8>();
    check_same_type::<<ContextApp as HasUnitType>::Unit, i16>();
}

// Property: `TypeOf<Context, Tag>` is the type that the context's wiring of `HasType` gives for the
// tag, through an `open` entry, a table of types, and a table of providers.
#[test]
fn type_of_reads_the_type_of_a_tag() {
    check_same_type::<TypeOf<ContextApp, Label>, String>();
    check_same_type::<TypeOf<TypeTableApp, Label>, i32>();
    check_same_type::<TypeOf<ProviderTableApp, Label>, i64>();
}
