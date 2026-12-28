//! Each entry of `BuildAndMergeOutputs`' table resolves: the builder serves every handler
//! component that it lists.
//!
//! See cgp-knowledge-base/cgp/reference/providers/dispatch_combinators.md.

use core::convert::Infallible;

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::dispatch::BuildAndMergeOutputs;
use cgp::extra::handler::{ComputerComponent, HandlerComponent, TryComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Employee {
    pub name: String,
    pub age: u32,
}

#[derive(CgpData)]
pub struct Name {
    pub name: String,
}

#[derive(CgpData)]
pub struct Age {
    pub age: u32,
}

#[cgp_producer]
pub fn build_name() -> Name {
    Name {
        name: "Ada".to_owned(),
    }
}

#[cgp_producer]
pub fn build_age() -> Age {
    Age { age: 36 }
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent: UseType<Infallible>,
    }
}

// Property: the builder serves each of the three components that `BuildWithHandlers` implements.
check_components! {
    #[check_providers(BuildAndMergeOutputs<Employee, Product![BuildName, BuildAge]>)]
    App {
        [ComputerComponent, TryComputerComponent, HandlerComponent]: ((), ()),
    }
}
