use syn::{Attribute, Generics, Ident, Item, ItemEnum, ItemStruct, ItemType, Visibility};

/// A module type: a struct, an enum, or a type alias declared in a `#[cgp_module]` module.
#[derive(Clone)]
pub enum ModuleTypeItem {
    /// A struct.
    Struct(ItemStruct),
    /// An enum.
    Enum(ItemEnum),
    /// A type alias.
    Alias(ItemType),
}

impl ModuleTypeItem {
    /// The module type of `item`, or `None` when it is not a struct, an enum, or a type alias.
    pub fn from_item(item: &Item) -> Option<Self> {
        match item {
            Item::Struct(item) => Some(Self::Struct(item.clone())),
            Item::Enum(item) => Some(Self::Enum(item.clone())),
            Item::Type(item) => Some(Self::Alias(item.clone())),
            _ => None,
        }
    }

    /// The type's name.
    pub fn ident(&self) -> &Ident {
        match self {
            Self::Struct(item) => &item.ident,
            Self::Enum(item) => &item.ident,
            Self::Alias(item) => &item.ident,
        }
    }

    /// The type's visibility.
    pub fn vis(&self) -> &Visibility {
        match self {
            Self::Struct(item) => &item.vis,
            Self::Enum(item) => &item.vis,
            Self::Alias(item) => &item.vis,
        }
    }

    /// The type's attributes.
    pub fn attrs(&self) -> &[Attribute] {
        match self {
            Self::Struct(item) => &item.attrs,
            Self::Enum(item) => &item.attrs,
            Self::Alias(item) => &item.attrs,
        }
    }

    /// The type's own generics, as the user wrote them.
    pub fn generics(&self) -> &Generics {
        match self {
            Self::Struct(item) => &item.generics,
            Self::Enum(item) => &item.generics,
            Self::Alias(item) => &item.generics,
        }
    }

    /// Whether the type is `pub`.
    pub fn is_public(&self) -> bool {
        matches!(self.vis(), Visibility::Public(_))
    }

    /// The type as an item.
    pub fn to_item(&self) -> Item {
        match self {
            Self::Struct(item) => Item::Struct(item.clone()),
            Self::Enum(item) => Item::Enum(item.clone()),
            Self::Alias(item) => Item::Type(item.clone()),
        }
    }
}
