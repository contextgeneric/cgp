//! A method whose output leaves its lifetime out, as `fn label(&self) -> &str`, borrows from the
//! context through a dyn value too.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn.md.

// `named_receiver` leaves the lifetime of its output out beside a receiver that names one.
#![allow(mismatched_lifetime_syntaxes, clippy::needless_lifetimes)]

use std::borrow::Cow;

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;
use futures::executor::block_on;

#[cgp_component(Labeler)]
#[derive_dyn]
pub trait CanLabel {
    fn label(&self) -> &str;

    fn word(&self, index: usize) -> Option<&str>;

    fn shouted(&self) -> Cow<'_, str>;

    fn counter(&self) -> Box<dyn Fn(&str) -> usize + '_>;

    fn named_receiver<'a>(&'a self) -> &str;
}

#[cgp_impl(new LabelByName)]
impl Labeler {
    fn label(&self, #[implicit] name: &str) -> &str {
        name
    }

    fn word(&self, index: usize, #[implicit] name: &str) -> Option<&str> {
        name.split(' ').nth(index)
    }

    fn shouted(&self, #[implicit] name: &str) -> Cow<'_, str> {
        Cow::Owned(name.to_uppercase())
    }

    fn counter(&self, #[implicit] name: &str) -> Box<dyn Fn(&str) -> usize + '_> {
        Box::new(move |part| name.matches(part).count())
    }

    fn named_receiver<'a>(&'a self, #[implicit] name: &'a str) -> &str {
        name
    }
}

#[cgp_component(LabelFetcher)]
#[derive_dyn]
#[async_trait::async_trait]
#[extend(Sync)]
pub trait CanFetchLabel {
    async fn fetch_label(&self) -> &str;
}

#[cgp_impl(new FetchName)]
#[async_trait::async_trait]
#[uses(Sync)]
impl LabelFetcher {
    async fn fetch_label(&self, #[implicit] name: &str) -> &str {
        name
    }
}

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub labeler: Box<dyn DynLabeler<App> + Send + Sync>,
    pub label_fetcher: Box<dyn DynLabelFetcher<App> + Send + Sync>,
}

delegate_components! {
    App {
        LabelerComponent: UseDyn<Symbol!("labeler")>,
        LabelFetcherComponent: UseDyn<Symbol!("label_fetcher")>,
    }
}

// Property: for each method of the two components, the call through the dyn value returns what the
//   stored provider returns, borrowed from the context.
// Concern: the generated method takes `&self` before the context, and Rust ties an output without
//   a lifetime to `&self`, so the result would borrow from the dyn value.
// Handled: the generated method names the context's lifetime in the output.
// Inputs: each place where an output leaves its lifetime out: a reference, alone and inside
//   another type, a `'_`, a trait object whose own `Fn(&str)` keeps its lifetime, a receiver with
//   a named lifetime, and an `async fn`.
#[test]
fn an_elided_output_borrows_from_the_context() {
    let app = App {
        name: "Ada Lovelace".to_owned(),
        labeler: Box::new(AsDyn::<LabelByName>::new()),
        label_fetcher: Box::new(AsDyn::<FetchName>::new()),
    };

    assert_eq!(app.label(), "Ada Lovelace");
    assert_eq!(app.word(1), Some("Lovelace"));
    assert_eq!(app.shouted(), "ADA LOVELACE");
    assert_eq!(app.counter()("a"), 2);
    assert_eq!(app.named_receiver(), "Ada Lovelace");
    assert_eq!(block_on(app.fetch_label()), "Ada Lovelace");
}
