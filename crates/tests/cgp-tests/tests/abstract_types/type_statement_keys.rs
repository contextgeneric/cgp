//! Each kind of key that a `type Key = Type;` statement accepts.
//!
//! Every test reads the type through the consumer trait, and states the expected type itself.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width;
}

#[cgp_type]
pub trait HasHeightType {
    type Height;
}

#[cgp_type { name: ValueTypeAtProviderComponent<Tag>, provider: ValueTypeAtProvider }]
pub trait HasValueTypeAt<Tag> {
    type Value;
}

// Its key has no parameter, so a table opens it to choose a type for each `Tag`.
#[cgp_type]
pub trait HasLabelType<Tag> {
    type Label;
}

#[cgp_type]
#[prefix(@app.size in DefaultNamespace)]
pub trait HasDepthType {
    type Depth;
}

#[cgp_type]
#[prefix(@app.size in DefaultNamespace)]
pub trait HasAreaType {
    type Area;
}

pub struct NameTag;

// Property: for a key `K` by its short name, its full name, or the path of its module,
//   `type K = T;` binds what the entry `K: UseType<T>` binds.
#[test]
fn a_statement_binds_a_type_by_each_name_of_a_key() {
    use width_type_provider::Width;

    pub struct App;

    delegate_components! {
        App {
            type Width = u32;
            type HeightTypeProviderComponent = u64;
            type value_type_at_provider::Value<NameTag> = String;
        }
    }

    pub fn has_types<C>()
    where
        C: HasWidthType<Width = u32>
            + HasHeightType<Height = u64>
            + HasValueTypeAt<NameTag, Value = String>,
    {
    }

    has_types::<App>();
}

// Property: a statement binds a type for the arguments of its key. When the key has parameters, it
//   binds the type for every argument, and the type may use the parameters.
#[test]
fn a_statement_binds_a_type_by_a_key_with_arguments_or_parameters() {
    use value_type_at_provider::Value;

    pub struct OneApp;

    pub struct EveryApp;

    delegate_components! {
        OneApp {
            type Value<NameTag> = String;
            type Value<u8> = u16;
        }
    }

    delegate_components! {
        EveryApp {
            type <Tag> Value<Tag> = Vec<Tag>;
        }
    }

    pub fn has_types<C>()
    where
        C: HasValueTypeAt<NameTag, Value = String> + HasValueTypeAt<u8, Value = u16>,
    {
    }

    pub fn has_every_type<C, Tag>()
    where
        C: HasValueTypeAt<Tag, Value = Vec<Tag>>,
    {
    }

    has_types::<OneApp>();
    has_every_type::<EveryApp, NameTag>();
}

// Property: a statement on a list binds the type to each key of the list.
#[test]
fn a_statement_binds_one_type_to_a_list_of_keys() {
    use height_type_provider::Height;
    use width_type_provider::Width;

    pub struct App;

    delegate_components! {
        App {
            type [Width, Height] = u32;
        }
    }

    pub fn has_types<C>()
    where
        C: HasWidthType<Width = u32> + HasHeightType<Height = u32>,
    {
    }

    has_types::<App>();
}

// Property: a statement on a namespace path binds the type of the key in the path, or of each key
//   in its group.
#[test]
fn a_statement_binds_a_type_by_a_namespace_path() {
    use area_type_provider::Area;

    pub struct App;

    pub struct GroupApp;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            type @app.size.depth_type_provider::Depth = u8;
            type @app.size.Area = u16;
        }
    }

    delegate_components! {
        GroupApp {
            namespace DefaultNamespace;

            type @app.size.{DepthTypeProviderComponent, Area} = u32;
        }
    }

    pub fn has_types<C, Depth, Area>()
    where
        C: HasDepthType<Depth = Depth> + HasAreaType<Area = Area>,
    {
    }

    has_types::<App, u8, u16>();
    has_types::<GroupApp, u32, u32>();
}

// Property: a statement on a path under `open` binds the type for the argument of the trait that
//   the last segment names.
#[test]
fn a_statement_binds_a_type_for_one_argument_under_open() {
    use label_type_provider::Label;

    pub struct App;

    delegate_components! {
        App {
            open Label;

            type @Label.u32 = String;
            type @Label.<T> Vec<T> = T;
        }
    }

    pub fn has_types<C>()
    where
        C: HasLabelType<u32, Label = String> + HasLabelType<Vec<u8>, Label = u8>,
    {
    }

    has_types::<App>();
}
