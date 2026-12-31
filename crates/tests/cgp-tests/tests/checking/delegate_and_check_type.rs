//! The checks that `delegate_and_check_components!` writes for a `type Key = Type;` statement.
//!
//! The tests name the check trait as a bound, which holds only where the macro wrote a check.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_and_check_components.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width: Clone;
}

#[cgp_type]
pub trait HasHeightType {
    type Height: Clone;
}

#[cgp_type]
pub trait HasLabelType<Tag> {
    type Label: Clone;
}

#[cgp_type { name: ValueTypeAtProviderComponent<Tag>, provider: ValueTypeAtProvider }]
pub trait HasValueTypeAt<Tag> {
    type Value;
}

use height_type_provider::Height;
use label_type_provider::Label;
use value_type_at_provider::Value;
use width_type_provider::Width;

pub struct App;

delegate_and_check_components! {
    #[check_trait(CheckApp)]
    App {
        type Width = u32;

        #[check_params(u8, u16)]
        type Label = String;
    }
}

// Property: G2 and G5: a statement by the short name gets the check of the full key, without
//   parameters, or with each of those that `#[check_params]` names.
#[test]
fn a_statement_is_checked_like_an_entry() {
    pub fn has_checks<C>()
    where
        C: CheckApp<WidthTypeProviderComponent, ()>
            + CheckApp<LabelTypeProviderComponent, u8>
            + CheckApp<LabelTypeProviderComponent, u16>,
    {
    }

    has_checks::<App>();
}

pub struct ListApp;

delegate_and_check_components! {
    #[check_trait(CheckListApp)]
    ListApp {
        type [
            Width,
            Height,
            #[check_params(u8)]
            Label,
        ] = u32;
    }
}

// Property: G5: each key of a list is checked, with the attribute of its own.
#[test]
fn each_key_of_a_list_is_checked() {
    pub fn has_checks<C>()
    where
        C: CheckListApp<Width, ()> + CheckListApp<Height, ()> + CheckListApp<Label, u8>,
    {
    }

    has_checks::<ListApp>();
}

pub struct EveryApp;

delegate_and_check_components! {
    #[check_trait(CheckEveryApp)]
    EveryApp {
        #[check_params(Tag)]
        type <Tag> Value<Tag> = Vec<Tag>;
    }
}

// Property: G5: a key with parameters is checked for every argument.
#[test]
fn a_key_with_parameters_is_checked_for_each_argument() {
    pub fn has_check<C: CheckEveryApp<Value<Tag>, Tag>, Tag>() {}

    has_check::<EveryApp, u8>();
}
