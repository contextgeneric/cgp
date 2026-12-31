//! `#[skip_check]` on a `type Key = Type;` statement.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_and_check_components.md.

use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

#[cgp_type]
pub trait HasTokenType {
    type Token: Clone;
}

use token_type_provider::Token;

/// A type that misses the bound of `Token`, so that a check would fail to compile.
pub struct OneUseToken;

pub struct App;

delegate_and_check_components! {
    App {
        #[skip_check]
        type Token = OneUseToken;
    }
}

// Property: G5: `#[skip_check]` leaves out the check, and not the binding.
#[test]
fn a_skipped_statement_still_binds_its_type() {
    pub fn has_entry<C: DelegateComponent<Token, Delegate = UseType<OneUseToken>>>() {}

    has_entry::<App>();
}
