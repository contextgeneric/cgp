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

// Property: for all modules `m` with a `#[cgp_type]` trait and a glob import that brings in another
//   module with the name of the key's public one, the trait in `m` compiles. In `m`, that name
//   leads to the key of the trait in `m`.
// Inputs: a glob of a module of this crate, of a module of another crate, and of the module around
//   `m`, whose trait has another name than the one in `m`.
// Concern: Rust refuses an import through a macro's name that a glob brings in too.
// Handled: the macro's imports go through the key's private module. The first two globs bring in no
//   such module, and the third one brings it in under another name.
#[test]
fn a_glob_import_of_the_same_module_name_leaves_the_key_alone() {
    let item: <beside_another_module::App as beside_another_module::HasItemType>::Item = 1;
    let error: <beside_another_crate::App as beside_another_crate::HasErrorType>::Error = 2;
    let entry: <loading::storing::App as loading::storing::HasStoredType>::Entry = 3;

    assert_eq!(u32::from(item) + u32::from(error) + entry, 6);
}
