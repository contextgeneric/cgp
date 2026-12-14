//! `check_components!` passes for a `UseDyn` entry, which checks the field and its dyn type, and
//! `#[check_providers]` passes for each provider the context can choose at runtime. The file holds
//! only the checks, which compile exactly when they pass; `configuration_selects_the_provider.rs`
//! shows a stored provider answering, and a provider that the context cannot satisfy fails at
//! compile time, which a test in this target cannot show.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use std::sync::Arc;

use cgp::core::component::UseDyn;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetFormally)]
impl Greeter {
    fn greet(&self, #[implicit] title: &str, #[implicit] name: &str) -> String {
        format!("Good morning, {title} {name}.")
    }
}

#[cgp_impl(new GreetCasually)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hi, {name}!")
    }
}

#[derive(HasField)]
pub struct App {
    pub title: String,
    pub name: String,
    pub greeter: Arc<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

// Property: the `UseDyn` entry passes `check_components!`, which checks the field and its dyn
//   type, and each selectable provider passes `#[check_providers]` against `App`.
check_components! {
    App {
        GreeterComponent,
    }
}

check_components! {
    #[check_trait(CheckSelectableGreeters)]
    #[check_providers(GreetFormally, GreetCasually)]
    App {
        GreeterComponent,
    }
}
