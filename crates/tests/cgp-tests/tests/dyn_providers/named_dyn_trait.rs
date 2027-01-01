//! `#[derive_dyn(Name)]` names the dyn-compatible trait, for a component whose default name,
//! `Dyn` followed by the provider trait's name, would clash with another item.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/derive_dyn.md.

use cgp::core::component::{AsDyn, UseDyn};
use cgp::prelude::*;

/// A user's own item with the default name, which the attribute's argument avoids.
pub struct DynAnnouncer;

#[cgp_component(Announcer)]
#[derive_dyn(AnnouncerObject)]
pub trait CanAnnounce {
    fn announce(&self, news: &str) -> String;
}

#[cgp_impl(new Shout)]
impl Announcer {
    fn announce(&self, news: &str) -> String {
        format!("{}!", news.to_uppercase())
    }
}

#[derive(HasField)]
pub struct App {
    pub announcer: Box<dyn AnnouncerObject<App>>,
}

delegate_components! {
    App {
        AnnouncerComponent: UseDyn<Symbol!("announcer")>,
    }
}

// Property: `#[derive_dyn(AnnouncerObject)]` generates the dyn-compatible trait under that name, so
//   a field of `dyn AnnouncerObject<App>` serves `UseDyn` beside a user's item named
//   `DynAnnouncer`.
#[test]
fn the_named_trait_serves_use_dyn() {
    let app = App {
        announcer: Box::new(AsDyn::<Shout>::new()),
    };

    assert_eq!(app.announce("released"), "RELEASED!");
}
