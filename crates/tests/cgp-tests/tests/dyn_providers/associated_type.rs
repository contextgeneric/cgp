//! A component's associated type passes through the dyn-compatible trait, and the dyn type names
//! it, so the context's call returns the stored value's output.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

#[cgp_component(TemplateRenderer)]
#[derive_dyn]
pub trait CanRenderTemplate {
    type Output;

    fn render(&self, template: &str) -> Self::Output;
}

#[cgp_impl(new RenderUpper)]
impl TemplateRenderer {
    type Output = String;

    fn render(&self, template: &str) -> String {
        template.to_uppercase()
    }
}

#[cgp_impl(new RenderLength)]
impl TemplateRenderer {
    type Output = String;

    fn render(&self, template: &str) -> String {
        template.len().to_string()
    }
}

#[derive(HasField)]
pub struct App {
    pub renderer: Box<dyn DynTemplateRenderer<App, Output = String>>,
}

delegate_components! {
    App {
        TemplateRendererComponent: UseDyn<Symbol!("renderer")>,
    }
}

// Property: for all providers P whose `Output` is the type the dyn type names, a context whose
//   field holds `AsDyn<P>` returns `P`'s output from `render`, typed as that `Output`.
// Inputs: two providers with the same `Output`, each stored in turn in a field whose dyn type
//   names `Output = String`.
#[test]
fn the_named_associated_type_carries_the_output() {
    let upper = App {
        renderer: Box::new(AsDyn::<RenderUpper>::new()),
    };
    let length = App {
        renderer: Box::new(AsDyn::<RenderLength>::new()),
    };

    let rendered: String = upper.render("hello");
    assert_eq!(rendered, "HELLO");
    assert_eq!(length.render("hello"), "5");
}
