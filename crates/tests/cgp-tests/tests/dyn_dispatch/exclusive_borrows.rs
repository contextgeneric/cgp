//! A component whose methods borrow the value exclusively and by shared reference.

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Counter)]
#[derive_dyn_dispatch]
pub trait CanCount<Value> {
    fn add(&mut self, #[dispatch] value: &mut Value, amount: u64);

    fn read(&self, #[dispatch] value: &Value) -> u64;
}

#[cgp_impl(new CountNumber)]
impl Counter<u64> for App {
    fn add(&mut self, value: &mut u64, amount: u64) {
        *value += amount;
        self.calls += 1;
    }

    fn read(&self, value: &u64) -> u64 {
        *value
    }
}

pub type AnyCounter = Box<dyn DynDispatchCounter<App>>;

pub struct App {
    pub calls: u32,
}

delegate_components! {
    App {
        open CounterComponent;

        @CounterComponent.u64: CountNumber,
        @CounterComponent.AnyCounter: UseDynDispatch,
    }
}

// Property: for all values `v`, a `&mut` method called with a pointer to `v` changes `v` and the
//   context as the method called with `v` does.
// Inputs: a context and a value that one call both change, and a second call that reads the value.
#[test]
fn an_exclusive_borrow_changes_the_value_behind_the_pointer() {
    let mut app = App { calls: 0 };
    let mut counter: AnyCounter = Box::new(1_u64);

    app.add(&mut counter, 4);

    assert_eq!(app.read(&counter), 5);
    assert_eq!(app.calls, 1);
}
