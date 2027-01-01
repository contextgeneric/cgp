//! `#[cgp_type]` on a trait in a function's body, where rustdoc also puts the code of a doctest.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

use cgp::prelude::*;

// Property: a context binds the type of a trait in a function's body by the trait's key.
// Concern: the short name stands in a module, and a path through `super` misses an item in a body.
// Handled: a private module around both declares the key, so `super` in the alias reaches it there.
#[test]
fn a_type_trait_works_in_a_function() {
    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[cgp_type { name: ValueTypeAtProviderComponent<Tag>, provider: ValueTypeAtProvider }]
    pub trait HasValueTypeAt<Tag> {
        type Value;
    }

    pub struct App;

    delegate_components! {
        App {
            ScalarTypeProviderComponent: UseType<f64>,
            ValueTypeAtProviderComponent<u8>: UseType<String>,
        }
    }

    pub fn has_types<Context>()
    where
        Context: HasScalarType<Scalar = f64> + HasValueTypeAt<u8, Value = String>,
    {
    }

    has_types::<App>();
}
