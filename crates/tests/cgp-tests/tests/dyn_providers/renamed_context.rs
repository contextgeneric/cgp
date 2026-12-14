//! A component whose `context` argument renames the context still forwards it through `UseDyn`.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component { provider: Greeter, context: App }]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self, name: &str) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct Host {
    pub greeter: Arc<dyn DynGreeter<Host>>,
}

delegate_components! {
    Host {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

// Concern: the `UseDyn` body reads the field from the provider method's context parameter, whose
//   name follows the component's context, here `app` for `App`, not `__context__`.
// Handled: the body forwards the provider method's first parameter by its own name.
// Property: for all contexts c wired to `UseDyn` over a field holding `AsDyn<P>`, `c.greet(n)`
//   returns `P`'s greeting for n.
#[test]
fn a_renamed_context_reaches_the_dyn_value() {
    let host = Host {
        greeter: Arc::new(AsDyn::<GreetHello>::new()),
    };

    assert_eq!(host.greet("Ada"), "Hello, Ada!");
}
