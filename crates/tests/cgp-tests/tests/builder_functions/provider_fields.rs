//! A builder step whose source calls a provider that reads a context field.
//!
//! The provider runs on the partial record and reads the field there. The step therefore works once
//! the field is built, here by `build_field`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/builder.md.

use core::marker::PhantomData;

use cgp::core::field::impls::{IsNothing, IsPresent};
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn label(&self) -> String;
}

#[cgp_impl(new LabelFromName)]
impl Labeler {
    fn label(&self, #[implicit] name: &str) -> String {
        format!("[{name}]")
    }
}

#[cgp_fn]
#[uses(CanLabel)]
#[builder(title => build_title)]
pub fn make_title(&self) -> String {
    self.label()
}

#[derive(Debug, PartialEq, CgpData)]
pub struct Page {
    pub name: String,
    pub title: String,
}

delegate_components! {
    Page {
        LabelerComponent: LabelFromName,
    }
}

// Property: a partial record that holds the field a provider reads can use that provider, through
//   the record's forwarded wiring.
// Relies on: the forwarding of Page's wiring to its partial records (partial_record_wiring.rs).
// Reaches: the check names the partial record with `name` present and `title` absent, the one on
//   which build_title runs below.
check_components! {
    #[check_trait(CheckNamedPartialPage)]
    __PartialPage<IsPresent, IsNothing> {
        LabelerComponent,
    }
}

// Concern: the provider reads `name` through `HasField`, which a partial record implements only for
//   the fields it holds. The step could then fail even after `name` is built, or read a value other
//   than the one built.
// Handled: the provider runs with the partial record as its context, whose `HasField` impl for a
//   present field returns the built value.
// Property: for all names, building `name` and then running build_title gives the Page whose title
//   is the provider's label of that name.
// Reaches: build_field inserts `name` first, so the provider's `HasField` bound holds. The two
//   names differ. A provider that returned a fixed label, rather than reading the built field,
//   therefore fails one of them.
#[test]
fn step_reads_a_built_field_through_a_provider() {
    for name in ["home", "about"] {
        let page = Page::builder()
            .build_field(PhantomData::<Symbol!("name")>, name.to_owned())
            .build_title()
            .finalize_build();

        assert_eq!(
            page,
            Page {
                name: name.to_owned(),
                title: format!("[{name}]"),
            },
            "the title of {name:?}",
        );
    }
}
