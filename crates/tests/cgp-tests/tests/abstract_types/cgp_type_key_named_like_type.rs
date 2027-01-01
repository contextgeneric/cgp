//! `#[cgp_type]` whose key has the name of the abstract type.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

pub mod types {
    use cgp::prelude::*;

    #[cgp_type { name: Scalar, provider: ScalarProvider }]
    pub trait HasScalarType {
        type Scalar;
    }
}

use cgp::prelude::*;
use types::HasScalarType;

pub struct ByKey;

delegate_components! {
    ByKey {
        type types::Scalar = u8;
    }
}

pub struct ByShortName;

delegate_components! {
    ByShortName {
        type types::scalar_provider::Scalar = u16;
    }
}

// Property: a key with the name of its type binds the type like any other key, by its own path and
//   by that of its short name.
// Concern: the key and its short name then have one name, which one module cannot hold twice.
// Handled: the short name stands in a module of its own, inside that of the key.
#[test]
fn a_key_can_have_the_name_of_its_type() {
    let by_key: <ByKey as HasScalarType>::Scalar = 1;
    let by_short_name: <ByShortName as HasScalarType>::Scalar = 2;

    assert_eq!(u16::from(by_key) + by_short_name, 3);
}
