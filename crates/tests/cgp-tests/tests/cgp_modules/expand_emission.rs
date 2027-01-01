//! The canonical emission of a module: the user's module stays a private module under its own
//! name, and a glob re-export carries the module's visibility; a re-export that is not `pub`
//! takes `#[allow(unused_imports)]`, since rustc warns when the parent uses none of its names.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp_macro_test_util::snapshot_cgp_module;

snapshot_cgp_module! {
    #[cgp_module(CanName)]
    mod names {
        /// A name.
        pub struct Name(pub String);
    }

    // Shows: `mod names` holds `Name` as written and `CanName`, whose impl sets `type Name = Name`;
    //   `#[allow(unused_imports)] use names::*;` follows, without `pub`.
    expand_private_module(output) {
        insta::assert_snapshot!(output, @"
        mod names {
            /// A name.
            pub struct Name(pub String);
            ///The trait for the `names` module.
            pub trait CanName {
                /// A name.
                type Name;
            }
            impl<__Context__> CanName for __Context__ {
                /// A name.
                type Name = Name;
            }
        }
        #[allow(unused_imports)]
        use names::*;
        ")
    }
}

snapshot_cgp_module! {
    #[cgp_module(CanTitle)]
    pub mod titles {
        /// A title.
        pub struct Title(pub String);
    }

    // Shows: `pub use titles::*;` follows `mod titles`, without an `allow`.
    expand_public_module(output) {
        insta::assert_snapshot!(output, @"
        mod titles {
            /// A title.
            pub struct Title(pub String);
            ///The trait for the `titles` module.
            pub trait CanTitle {
                /// A title.
                type Title;
            }
            impl<__Context__> CanTitle for __Context__ {
                /// A title.
                type Title = Title;
            }
        }
        pub use titles::*;
        ")
    }
}
