//! Values of several types in one list, each encoded by the provider that the context wires for its
//! real type.

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dyn_dispatch]
pub trait CanEncode<Value> {
    fn encode(&self, #[dispatch] value: &Value) -> String;
}

#[cgp_impl(new EncodeQuoted)]
impl Encoder<String> {
    fn encode(&self, value: &String, #[implicit] quote: &str) -> String {
        format!("{quote}{value}{quote}")
    }
}

#[cgp_impl(new EncodePlain)]
impl<Value: ToString> Encoder<Value> {
    fn encode(&self, value: &Value) -> String {
        value.to_string()
    }
}

#[cgp_impl(new EncodeList)]
#[uses(CanEncode<Value>)]
impl<Value> Encoder<Vec<Value>> {
    fn encode(&self, value: &Vec<Value>) -> String {
        let items: Vec<String> = value.iter().map(|item| self.encode(item)).collect();
        format!("[{}]", items.join(","))
    }
}

pub type AnyValue<Context> = Box<dyn DynDispatchEncoder<Context>>;

#[derive(HasField)]
pub struct App {
    pub quote: String,
}

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.String: EncodeQuoted,
        @EncoderComponent.u64: EncodePlain,
        @EncoderComponent.<Value> Vec<Value>: EncodeList,
        @EncoderComponent.AnyValue<App>: UseDynDispatch,
    }
}

pub struct PlainApp;

delegate_components! {
    PlainApp {
        open EncoderComponent;

        @EncoderComponent.String: EncodePlain,
        @EncoderComponent.AnyValue<PlainApp>: UseDynDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: [String, u64, AnyValue<App>, Vec<AnyValue<App>>],
    }
}

check_components! {
    PlainApp {
        EncoderComponent: AnyValue<PlainApp>,
    }
}

// Property: for all values `v: V` and contexts `c`, `c.encode(&p)` returns what `c.encode(&v)`
//   does, where `p` holds `v` as a trait object.
// Inputs: values of two types with providers of their own, one of which reads a field of the
//   context, and a list that holds trait objects, itself behind a trait object.
#[test]
fn each_value_reaches_the_provider_for_its_own_type() {
    let app = App {
        quote: "'".to_owned(),
    };

    let list: Vec<AnyValue<App>> = vec![
        Box::new("a".to_owned()),
        Box::new(1_u64),
        Box::new(vec![2_u64, 3]),
    ];
    assert_eq!(app.encode(&list), "['a',1,[2,3]]");

    let nested: AnyValue<App> = Box::new(list);
    assert_eq!(app.encode(&nested), "['a',1,[2,3]]");
}

// Property: the context chooses the provider, also for a value behind a trait object.
// Inputs: one `String` for each of two contexts, which wire different providers for it.
#[test]
fn each_context_encodes_the_same_type_by_its_own_wiring() {
    let app = App {
        quote: "'".to_owned(),
    };
    let quoted: AnyValue<App> = Box::new("a".to_owned());
    let plain: AnyValue<PlainApp> = Box::new("a".to_owned());

    assert_eq!(app.encode(&quoted), "'a'");
    assert_eq!(PlainApp.encode(&plain), "a");
}
