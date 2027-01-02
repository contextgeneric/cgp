//! A context that implements the consumer trait itself, without a wiring table.

use cgp::prelude::*;

#[cgp_component(Scaler)]
#[derive_dyn_dispatch]
pub trait CanScale<Value> {
    fn scale(self, #[dispatch] value: &Value) -> u32;
}

pub struct App(pub u32);

impl CanScale<u8> for App {
    fn scale(self, value: &u8) -> u32 {
        self.0 * u32::from(*value)
    }
}

// The blanket impl is bounded by the consumer trait, which this impl calls for the value.
impl CanScale<Box<dyn DynDispatchScaler<App>>> for App {
    fn scale(self, value: &Box<dyn DynDispatchScaler<App>>) -> u32 {
        value.as_ref().dyn_scale(self)
    }
}

// Property: a value becomes a trait object for every context that implements the consumer trait for
//   it, whether by wiring or by an impl of its own.
// Inputs: a context without wiring, which the method takes by value.
#[test]
fn a_direct_impl_of_the_consumer_trait_is_enough() {
    let value: Box<dyn DynDispatchScaler<App>> = Box::new(3_u8);

    assert_eq!(App(4).scale(&value), 12);
}
