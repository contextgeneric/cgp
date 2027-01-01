//! The bound of an abstract type may name what the bound of any associated type may name: the
//! context as `Self`, a supertrait's type, the type itself, and a type or trait whose name is that
//! of the abstract type.
//!
//! Both generated impls repeat the bound over a parameter that stands for the type, so each case is
//! wired through `UseType` and through `WithType`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

use core::any::TypeId;
use core::fmt::{Display, Formatter};
use std::error::Error;

use cgp::core::types::WithType;
use cgp::prelude::*;

pub struct App;

pub struct OtherApp;

fn check_same_type<Actual: 'static, Expected: 'static>() {
    assert_eq!(TypeId::of::<Actual>(), TypeId::of::<Expected>());
}

#[cgp_type]
pub trait HasRunnerType: Sized {
    type Runner: From<Self>;
}

pub struct Runner;

impl From<App> for Runner {
    fn from(_: App) -> Self {
        Self
    }
}

impl From<OtherApp> for Runner {
    fn from(_: OtherApp) -> Self {
        Self
    }
}

// Property: a bound that names `Self` holds for the context.
#[test]
fn a_bound_may_name_the_context() {
    check_same_type::<<App as HasRunnerType>::Runner, Runner>();
    check_same_type::<<OtherApp as HasRunnerType>::Runner, Runner>();
}

#[cgp_type]
pub trait HasAmountType {
    type Amount;
}

#[cgp_type]
pub trait HasPriceType: HasAmountType {
    type Price: Into<Self::Amount> + PartialEq<Self::Price>;
}

// Property: a bound that names a supertrait's type holds for the type that the context chooses
// there.
#[test]
fn a_bound_may_name_the_type_of_a_supertrait() {
    check_same_type::<<App as HasPriceType>::Price, u32>();
    check_same_type::<<OtherApp as HasPriceType>::Price, u8>();
}

#[derive(Debug)]
pub struct AppError;

impl Display for AppError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("app error")
    }
}

impl Error for AppError {}

// The type and the trait in its bound have one name.
#[cgp_type]
pub trait HasFailureType {
    type Error: Error;
}

pub struct Connection;

// The type and a struct in its bound have one name.
#[cgp_type]
pub trait HasConnectionType {
    type Connection: From<Connection>;
}

// The type and a parameter of the trait have one name.
#[cgp_type]
pub trait HasItemType<Item> {
    type Item: From<Item>;
}

// The type and the context's parameter have one name.
#[cgp_type {
    provider: ContextTypeProvider,
    context: Context,
}]
pub trait HasContextType {
    type Context;
}

// Property: a name in a bound means what it means in the trait, also when the abstract type has the
// same name.
#[test]
fn a_bound_may_name_what_the_type_is_called() {
    check_same_type::<<App as HasFailureType>::Error, AppError>();
    check_same_type::<<App as HasConnectionType>::Connection, Connection>();
    check_same_type::<<App as HasItemType<u8>>::Item, u64>();
    check_same_type::<<App as HasContextType>::Context, String>();

    check_same_type::<<OtherApp as HasFailureType>::Error, AppError>();
    check_same_type::<<OtherApp as HasConnectionType>::Connection, Connection>();
    check_same_type::<<OtherApp as HasItemType<u8>>::Item, u64>();
    check_same_type::<<OtherApp as HasContextType>::Context, String>();
}

delegate_components! {
    App {
        RunnerTypeProviderComponent: UseType<Runner>,
        AmountTypeProviderComponent: UseType<u64>,
        PriceTypeProviderComponent: UseType<u32>,
        ErrorTypeProviderComponent: UseType<AppError>,
        ConnectionTypeProviderComponent: UseType<Connection>,
        ItemTypeProviderComponent: UseType<u64>,
        ContextTypeProviderComponent: UseType<String>,
    }
}

delegate_components! {
    OtherApp {
        RunnerTypeProviderComponent: WithType<Runner>,
        AmountTypeProviderComponent: WithType<u16>,
        PriceTypeProviderComponent: WithType<u8>,
        ErrorTypeProviderComponent: WithType<AppError>,
        ConnectionTypeProviderComponent: WithType<Connection>,
        ItemTypeProviderComponent: WithType<u64>,
        ContextTypeProviderComponent: WithType<String>,
    }
}
