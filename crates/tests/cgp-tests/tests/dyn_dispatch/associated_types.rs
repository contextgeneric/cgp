//! A component with an associated type and a further type parameter, under a name that the
//! attribute gives the dyn-compatible trait.

use core::panic::Location;

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Renderer)]
#[derive_dyn_dispatch(Renderable)]
pub trait CanRender<Format, Value> {
    type Output;

    #[track_caller]
    fn render(&self, format: &Format, #[dispatch] value: &Value) -> Self::Output;
}

pub struct Html;
pub struct Width;

#[cgp_impl(new RenderTag)]
impl Renderer<Html, String> {
    type Output = String;

    fn render(&self, _format: &Html, value: &String) -> String {
        format!("<p>{value}</p>")
    }
}

/// Returns the width, and the line of the caller, which `#[track_caller]` has to keep.
#[cgp_impl(new RenderWidth)]
impl Renderer<Width, String> {
    type Output = (usize, u32);

    #[track_caller]
    fn render(&self, _format: &Width, value: &String) -> (usize, u32) {
        (value.len(), Location::caller().line())
    }
}

pub type AnyRenderable<Format, Output> = Box<dyn Renderable<App, Format, Output = Output>>;

pub struct App;

delegate_components! {
    App {
        open RendererComponent;

        @RendererComponent.Html.String: RenderTag,
        @RendererComponent.Width.String: RenderWidth,
        @RendererComponent.<Format, Output> Format.AnyRenderable<Format, Output>: UseDynDispatch,
    }
}

check_components! {
    App {
        RendererComponent: [
            (Html, AnyRenderable<Html, String>),
            (Width, AnyRenderable<Width, (usize, u32)>),
        ],
    }
}

// Property: for all values `v` and arguments of the other type parameters, a trait object of `v`
//   has the associated type of `v`, which its type names, and gives the result of `v`.
// Inputs: one value under two formats, whose outputs have different types, by one wiring entry.
#[test]
fn a_trait_object_has_the_associated_type_of_its_value() {
    let html: AnyRenderable<Html, String> = Box::new("ab".to_owned());
    let output: String = App.render(&Html, &html);
    assert_eq!(output, "<p>ab</p>");

    let width: AnyRenderable<Width, (usize, u32)> = Box::new("ab".to_owned());
    assert_eq!(App.render(&Width, &width), (2, line!()));
}
