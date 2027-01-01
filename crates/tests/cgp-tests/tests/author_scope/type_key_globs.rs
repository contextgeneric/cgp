//! `#[cgp_type]` beside a glob import that brings in another module with the name of the key's own.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_type.md.

// Each glob stands for the clash alone, since the module's own names hide what it brings in.
#![allow(unused_imports)]

pub mod base {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasItemType {
        type Item;
    }
}

pub mod beside_another_module {
    use cgp::prelude::*;

    use super::base::*;

    #[cgp_type]
    pub trait HasItemType {
        type Item;
    }

    pub struct App;

    delegate_components! {
        App {
            type item_type_provider::Item = u8;
        }
    }
}

pub mod beside_another_crate {
    use cgp::core::error::*;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasErrorType {
        type Error;
    }

    pub struct App;

    delegate_components! {
        App {
            type error_type_provider::Error = u16;
        }
    }
}

pub mod loading {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasLoadedType {
        type Entry;
    }

    pub mod storing {
        use super::*;

        #[cgp_type]
        pub trait HasStoredType {
            type Entry;
        }

        pub struct App;

        delegate_components! {
            App {
                type entry_type_provider::Entry = u32;
            }
        }
    }
}

// Property: for all modules `m` with a `#[cgp_type]` trait and a glob import of a module `n`, where
//   `n` has the module of a key with the name of the one in `m`, the trait compiles, and a path
//   through that name in `m` is the key of the trait in `m`.
// Inputs: an `n` of the same crate, one of another crate, and one around `m` whose trait has
//   another name than the trait in `m`.
// Concern: Rust refuses an import through a name that a macro wrote and that a glob brings in too.
// Handled: the macro's import goes through a private module, which these globs do not bring in, or
//   bring in under another name.
#[test]
fn a_glob_import_of_the_same_module_name_leaves_the_key_alone() {
    let item: <beside_another_module::App as beside_another_module::HasItemType>::Item = 1;
    let error: <beside_another_crate::App as beside_another_crate::HasErrorType>::Error = 2;
    let entry: <loading::storing::App as loading::storing::HasStoredType>::Entry = 3;

    assert_eq!(u32::from(item) + u32::from(error) + entry, 6);
}
