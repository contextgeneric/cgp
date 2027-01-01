//! A `UseDyn` entry reached through a namespace path, for a component that `#[prefix]` registers
//! in `DefaultNamespace`, reads the dyn value as a bare component entry does.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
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
pub struct App {
    pub greeter: Box<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @app.GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

check_components! {
    App {
        GreeterComponent,
    }
}

// Concern: the namespace's route forwards the component through `RedirectLookup` before it reaches
//   `UseDyn`, so a bound of the `UseDyn` impl could fail to hold behind the redirect.
// Handled: the redirect forwards to the `UseDyn` impl with the same context, whose bounds hold for
//   `App`.
// Property: for all contexts c that wire `UseDyn<Tag>` at a namespace path over a field holding
//   `AsDyn<P>`, `c.greet(n)` returns `P`'s greeting for n.
// Relies on: the namespace's redirect to the entry at the component's path, which the `namespaces`
//   target tests, and `AsDyn<P>`'s forwarding, which `configuration_selects_the_provider.rs` tests.
// Reaches: the component is registered at `@app` and wired only there, so `greet` resolves through
//   the redirect; wiring another path fails to compile.
#[test]
fn use_dyn_at_a_namespace_path_reaches_the_dyn_value() {
    let app = App {
        greeter: Box::new(AsDyn::<GreetHello>::new()),
    };

    assert_eq!(app.greet("Ada"), "Hello, Ada!");
}
