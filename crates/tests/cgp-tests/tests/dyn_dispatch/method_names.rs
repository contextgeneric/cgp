//! The generated traits in scope beside a call of the component.

/// Every generated trait of a component with all three attributes, for a glob import.
pub mod component {
    use cgp::prelude::*;

    #[cgp_component(Encoder)]
    #[derive_dyn]
    #[derive_dispatch]
    #[derive_dyn_dispatch]
    pub trait CanEncode<Value> {
        fn encode(&self, #[dispatch] value: &Value) -> String;
    }

    #[cgp_impl(new EncodeText)]
    impl Encoder<String> {
        fn encode(&self, value: &String) -> String {
            value.clone()
        }
    }
}

use cgp::prelude::*;
use component::*;

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.String: EncodeText,
    }
}

// Concern: the blanket impl of the dyn-compatible trait covers every type, the context's included.
//   With a method called `encode`, the call would be ambiguous (`E0034`).
// Handled: each method of the trait has the prefix `dyn_`.
#[test]
fn the_component_method_is_callable_beside_a_glob_import() {
    assert_eq!(App.encode(&"a".to_owned()), "a");
}
