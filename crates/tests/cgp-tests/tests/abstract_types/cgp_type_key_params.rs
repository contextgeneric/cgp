//! The short name of a `#[cgp_type]` key that has parameters, in the wiring of a context.
//!
//! The key takes its parameters from `name:`, and its short name takes the same ones.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

use cgp::prelude::*;

#[cgp_type { name: ValueTypeAtProviderComponent<Tag>, provider: ValueTypeAtProvider }]
pub trait HasValueTypeAt<Tag> {
    type Value;
}

#[cgp_type { name: NameTypeProviderComponent<'a>, provider: NameTypeProvider }]
pub trait HasNameType<'a> {
    type Name;
}

#[cgp_type { name: ViewTypeAtProviderComponent<'a, Tag>, provider: ViewTypeAtProvider }]
pub trait HasViewTypeAt<'a, Tag> {
    type View;
}

pub struct Width;

pub struct Height;

// Property: a key by its short name with arguments binds the type for those arguments alone, and
// the full key names the same entry.
#[test]
fn a_short_name_with_arguments_binds_one_type() {
    use value_type_at_provider::Value;

    pub struct App;

    delegate_components! {
        App {
            Value<Width>: UseType<u32>,
            Value<Height>: UseType<u64>,
        }
    }

    check_components! {
        App {
            ValueTypeAtProviderComponent<Width>: Width,
            ValueTypeAtProviderComponent<Height>: Height,
        }
    }

    pub fn has_values<C>()
    where
        C: HasValueTypeAt<Width, Value = u32> + HasValueTypeAt<Height, Value = u64>,
    {
    }

    has_values::<App>();
}

// Property: a key by its short name with parameters of the entry binds the type for every argument.
// Inputs: a type parameter, a lifetime, and both.
#[test]
fn a_short_name_with_parameters_binds_a_type_for_each_argument() {
    use name_type_provider::Name;
    use value_type_at_provider::Value;
    use view_type_at_provider::View;

    pub struct App;

    delegate_components! {
        App {
            <Tag> Value<Tag>: UseType<Vec<Tag>>,
            <'a> Name<'a>: UseType<&'a str>,
            <'a, Tag> View<'a, Tag>: UseType<(&'a str, Tag)>,
        }
    }

    pub fn has_types<C, Tag>()
    where
        C: HasValueTypeAt<Tag, Value = Vec<Tag>>,
        C: for<'a> HasNameType<'a, Name = &'a str>,
        C: for<'a> HasViewTypeAt<'a, Tag, View = (&'a str, Tag)>,
    {
    }

    has_types::<App, Width>();
}
