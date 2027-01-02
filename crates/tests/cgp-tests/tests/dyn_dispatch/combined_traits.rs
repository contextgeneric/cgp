//! One trait object that serves two components, through a trait that combines their dyn-compatible
//! traits.

use cgp::core::component::UseDynDispatch;
use cgp::core::macros::blanket_trait;
use cgp::prelude::*;

#[cgp_component(Encoder)]
#[derive_dyn_dispatch]
pub trait CanEncode<Value> {
    fn encode(&self, #[dispatch] value: &Value) -> String;
}

#[cgp_component(Sizer)]
#[derive_dyn_dispatch]
pub trait CanSize<Value> {
    type Size;

    fn size(&self, #[dispatch] value: &Value) -> Self::Size;
}

#[blanket_trait]
pub trait DynBlock<Context>:
    DynDispatchEncoder<Context> + DynDispatchSizer<Context, Size = usize> + Send
{
}

#[cgp_impl(new UseText)]
impl Encoder<String> {
    fn encode(&self, value: &String) -> String {
        value.clone()
    }
}

#[cgp_impl(UseText)]
impl Sizer<String> {
    type Size = usize;

    fn size(&self, value: &String) -> usize {
        value.len()
    }
}

pub type Block = Box<dyn DynBlock<App>>;

pub struct App;

delegate_components! {
    App {
        open { EncoderComponent, SizerComponent };

        @EncoderComponent.String: UseText,
        @SizerComponent.String: UseText,

        @EncoderComponent.Block: UseDynDispatch,
        @SizerComponent.Block: UseDynDispatch,
    }
}

check_components! {
    App {
        EncoderComponent: Block,
        SizerComponent: Block,
    }
}

// Property: for all values `v` of a combined trait object, each component gives its result for `v`.
// Inputs: two components, one of which has an associated type that the combined trait fixes.
#[test]
fn one_trait_object_serves_two_components() {
    let block: Block = Box::new("ab".to_owned());

    assert_eq!(App.encode(&block), "ab");
    assert_eq!(App.size(&block), 2);
}
