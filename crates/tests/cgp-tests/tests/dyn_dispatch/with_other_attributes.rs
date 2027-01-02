//! A component with `#[derive_dyn]`, `#[derive_dispatch]`, and `#[derive_dyn_dispatch]`, which
//! share the `#[dispatch]` marker and each have a provider of their own.

use cgp::core::component::{AsDyn, UseDispatch, UseDyn, UseDynDispatch};
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dyn]
#[derive_dispatch]
#[derive_dyn_dispatch]
pub trait CanEncode<Value> {
    fn encode(&self, #[dispatch] value: &Value) -> String;
}

#[cgp_impl(new EncodePlain)]
impl<Value: ToString> Encoder<Value> {
    fn encode(&self, value: &Value) -> String {
        value.to_string()
    }
}

#[cgp_impl(new EncodeLoud)]
impl Encoder<String> {
    fn encode(&self, value: &String) -> String {
        value.to_uppercase()
    }
}

pub type AnyValue = Box<dyn DynDispatchEncoder<App>>;

#[derive(CgpData)]
pub enum Item {
    Number(u64),
    Other(AnyValue),
}

#[derive(HasField)]
pub struct App {
    pub text_encoder: Box<dyn DynEncoder<App, String>>,
}

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.u64: EncodePlain,
        @EncoderComponent.String: UseDyn<Symbol!("text_encoder")>,
        @EncoderComponent.AnyValue: UseDynDispatch,
        @EncoderComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: [u64, String, AnyValue, Item],
    }
}

// Property: for all values `v`, a call with a trait object of `v` reaches the provider that the
//   context's field holds for the type of `v`.
// Inputs: two contexts whose fields hold different providers.
#[test]
fn a_trait_object_reaches_a_provider_from_a_field() {
    let plain = App {
        text_encoder: Box::new(AsDyn::<EncodePlain>::new()),
    };
    let loud = App {
        text_encoder: Box::new(AsDyn::<EncodeLoud>::new()),
    };
    let value: AnyValue = Box::new("a".to_owned());

    assert_eq!(plain.encode(&value), "a");
    assert_eq!(loud.encode(&value), "A");
}

// Property: for all enums with a variant that holds a trait object of `v`, a call with the enum
//   gives the result of `v`; and an enum behind a trait object gives that of its variant.
// Inputs: an enum inside a trait object inside the same enum, so that each dispatch contains the
//   other.
#[test]
fn a_trait_object_and_an_enum_hold_each_other() {
    let app = App {
        text_encoder: Box::new(AsDyn::<EncodeLoud>::new()),
    };

    assert_eq!(app.encode(&Item::Other(Box::new("a".to_owned()))), "A");
    assert_eq!(app.encode(&Item::Other(Box::new(Item::Number(3)))), "3");
}
