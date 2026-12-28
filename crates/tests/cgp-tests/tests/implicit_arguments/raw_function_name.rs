//! `#[cgp_fn]` on a function named with a raw identifier.
//!
//! The default trait name is the function's name in PascalCase, read without the `r#` prefix, which
//! cannot stand inside a longer identifier: `r#type` gives the trait `Type`. The method keeps the
//! name that the author wrote.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md.

use cgp::prelude::*;

#[cgp_fn]
fn r#type(&self, #[implicit] kind: &str) -> String {
    kind.to_owned()
}

#[derive(HasField)]
pub struct App {
    pub kind: String,
}

fn type_of<Context: Type>(context: &Context) -> String {
    context.r#type()
}

#[test]
fn a_raw_function_name_gives_a_plain_trait_name() {
    let app = App {
        kind: "app".to_owned(),
    };

    assert_eq!(type_of(&app), "app");
}
