//! A `type Key = Type;` statement on `HasType`, whose key `cgp` marks by hand.
//!
//! See cgp-knowledge-base/cgp/reference/components/has_type.md.

use cgp::core::types::{HasType, TypeProviderComponent};
use cgp::prelude::*;

pub struct NameTag;

pub struct AgeTag;

pub struct App;

delegate_components! {
    App {
        open TypeProviderComponent;

        type @TypeProviderComponent.NameTag = String;
        type @TypeProviderComponent.AgeTag = u8;
    }
}

// Property: a statement on the key of `HasType` binds the type of one tag.
#[test]
fn a_statement_binds_the_type_of_a_tag() {
    pub fn has_types<C>()
    where
        C: HasType<NameTag, Type = String> + HasType<AgeTag, Type = u8>,
    {
    }

    has_types::<App>();
}
