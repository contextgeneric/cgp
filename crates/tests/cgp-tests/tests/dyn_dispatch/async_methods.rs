//! An async method under the `async-trait` crate, through an `Arc` whose trait object is
//! `Send + Sync`.

use std::sync::Arc;

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;
use futures::executor::block_on;

#[cgp_component(Sender)]
#[derive_dyn_dispatch]
#[async_trait::async_trait]
#[extend(Sync)]
pub trait CanSend<Value: Sync> {
    async fn send(&self, #[dispatch] value: &Value) -> usize;
}

#[cgp_impl(new SendText)]
#[async_trait::async_trait]
impl Sender<String>
where
    Self: Sync,
{
    async fn send(&self, value: &String) -> usize {
        value.len()
    }
}

pub type SharedValue = Arc<dyn DynDispatchSender<App> + Send + Sync>;

pub struct App;

delegate_components! {
    App {
        open SenderComponent;

        @SenderComponent.String: SendText,
        @SenderComponent.SharedValue: UseDynDispatch,
    }
}

// Concern: the future of a call through a trait object could lose the `Send` that `async-trait`
//   gives the component's own.
// Handled: the attribute is copied to the dyn-compatible trait and both impls, and the value's
//   `Sync` is a supertrait of the former.
// Property: awaiting a call with a shared trait object gives the result of its value, also on
//   another thread.
#[test]
fn a_shared_trait_object_serves_another_thread() {
    let value: SharedValue = Arc::new("three".to_owned());
    let shared = value.clone();

    let on_thread = std::thread::spawn(move || {
        let future: Box<dyn Future<Output = usize> + Send + Unpin> = Box::new(App.send(&shared));
        block_on(future)
    });

    assert_eq!(on_thread.join().unwrap(), 5);
    assert_eq!(block_on(App.send(&value)), 5);
}
