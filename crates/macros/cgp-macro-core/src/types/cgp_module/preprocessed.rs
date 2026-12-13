use syn::{Ident, Visibility};

use crate::types::cgp_module::{ModuleAttributes, ModuleItems};

/// A `#[cgp_module]` module whose items and attributes passed the checks.
pub struct PreprocessedItemCgpModule {
    /// The generated trait's name.
    pub ident: Ident,
    /// The module's name.
    pub mod_ident: Ident,
    /// The module's visibility, which the glob re-export takes.
    pub vis: Visibility,
    /// The module's companion attributes; the others stay in their raw attributes.
    pub attributes: ModuleAttributes,
    /// The module's items, sorted by kind.
    pub items: ModuleItems,
}
