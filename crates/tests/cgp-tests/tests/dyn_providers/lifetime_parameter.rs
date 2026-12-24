//! A component with a lifetime parameter takes a higher-ranked dyn type in the field, so one value
//! serves calls with every lifetime.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(Labeler)]
#[derive_dyn]
pub trait CanLabel<'a> {
    fn label(&self, name: &'a str) -> &'a str;
}

#[cgp_impl(new FirstWord)]
impl<'a> Labeler<'a> {
    fn label(&self, name: &'a str) -> &'a str {
        name.split(' ').next().unwrap_or(name)
    }
}

#[derive(HasField)]
pub struct App {
    pub labeler: Box<dyn for<'a> DynLabeler<'a, App>>,
}

delegate_components! {
    App {
        LabelerComponent: UseDyn<Symbol!("labeler")>,
    }
}

// Property: for all lifetimes 'a, a context whose field holds a higher-ranked
//   `dyn for<'a> DynLabeler<'a, C>` returns the stored provider's label, borrowed for 'a.
// Inputs: a name that lives only inside the test's block, so the result's lifetime is that of the
//   argument and not of the context.
#[test]
fn one_value_serves_every_lifetime() {
    let app = App {
        labeler: Box::new(AsDyn::<FirstWord>::new()),
    };

    let first = {
        let name = String::from("Ada Lovelace");
        app.label(&name).to_owned()
    };

    assert_eq!(first, "Ada");
}
