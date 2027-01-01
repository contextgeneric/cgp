//! Two `#[cgp_type]` traits of one module whose abstract types have the same name.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

use cgp::prelude::*;

#[cgp_type(LoadErrorTypeProvider)]
pub trait HasLoadErrorType {
    type Error;
}

#[cgp_type(StoreErrorTypeProvider)]
pub trait HasStoreErrorType {
    type Error;
}

pub struct LoadError;

pub struct StoreError;

pub struct App;

delegate_components! {
    App {
        load_error_type_provider::Error: UseType<LoadError>,
        store_error_type_provider::Error: UseType<StoreError>,
    }
}

// Property: each short name is the key of its own trait.
// Concern: both short names are `Error`, and the traits stand in one module.
// Handled: each short name stands in a module that is named after its provider trait.
#[test]
fn two_types_of_one_name_have_a_key_each() {
    pub fn has_errors<C>()
    where
        C: HasLoadErrorType<Error = LoadError> + HasStoreErrorType<Error = StoreError>,
    {
    }

    has_errors::<App>();
}
