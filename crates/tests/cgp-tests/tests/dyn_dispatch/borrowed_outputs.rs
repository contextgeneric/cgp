//! Outputs that borrow from the value behind the pointer, and from the context.

use cgp::core::component::UseDynDispatch;
use cgp::prelude::*;

#[cgp_component(Viewer)]
#[derive_dyn_dispatch]
pub trait CanView<Value> {
    fn part<'a>(&self, #[dispatch] value: &'a Value) -> &'a str;

    fn title<'c>(&'c self, #[dispatch] value: &Value) -> &'c str;

    fn whole(#[dispatch] value: &Value) -> &str;
}

#[cgp_impl(new ViewText)]
impl Viewer<String> for App {
    fn part<'a>(&self, value: &'a String) -> &'a str {
        &value[..1]
    }

    fn title<'c>(&'c self, _value: &String) -> &'c str {
        &self.title
    }

    fn whole(value: &String) -> &str {
        value
    }
}

pub type AnyView = Box<dyn DynDispatchViewer<App>>;

pub struct App {
    pub title: String,
}

delegate_components! {
    App {
        open ViewerComponent;

        @ViewerComponent.String: ViewText,
        @ViewerComponent.AnyView: UseDynDispatch,
    }
}

fn app() -> App {
    App {
        title: "title".to_owned(),
    }
}

// Property: an output borrows through a trait object from what the component's method says it
//   borrows from, and from nothing else.
// Inputs: an output of the value that outlives the context, one of the context that outlives the
//   pointer, and an elided one of a method without a receiver, whose only borrow is the value.
#[test]
fn an_output_borrows_from_the_value_or_from_the_context() {
    let text: AnyView = Box::new("xy".to_owned());

    let part = {
        let short_lived = app();
        short_lived.part(&text)
    };
    assert_eq!(part, "x");

    let long_lived = app();
    let title = {
        let short_lived: AnyView = Box::new("q".to_owned());
        long_lived.title(&short_lived)
    };
    assert_eq!(title, "title");

    assert_eq!(<App as CanView<AnyView>>::whole(&text), "xy");
}
