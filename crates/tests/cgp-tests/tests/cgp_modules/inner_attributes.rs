//! A module may open with inner attributes, such as a `//!` comment or `#![allow(...)]`, which stay
//! inside it.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.
#![deny(non_snake_case)]

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_module;

snapshot_cgp_module! {
    #[cgp_module]
    pub mod labels {
        //! Inside.
        #![allow(non_snake_case)]

        /// A label.
        pub struct Label(pub String);
    }

    // Shows: both inner attributes open the body, in the order of the source.
    expand_inner_attributes(output) {
        insta::assert_snapshot!(output, @"
        mod labels {
            //! Inside.
            #![allow(non_snake_case)]
            /// A label.
            pub struct Label(pub String);
            ///The trait for the `labels` module.
            pub trait Labels {
                /// A label.
                type Label;
            }
            impl<__Context__> Labels for __Context__ {
                /// A label.
                type Label = Label;
            }
        }
        pub use labels::*;
        ")
    }
}

#[cgp_module(CanScale)]
pub mod scaling {
    //! Functions with a name that the lint refuses.
    #![allow(non_snake_case)]

    pub fn scaleX(&self, #[implicit] x: u32) -> u32 {
        x * 2
    }
}

#[derive(HasField)]
pub struct App {
    pub x: u32,
}

// Property: an inner attribute applies to the whole module: the function compiles under the file's
// `deny` of the lint.
#[test]
fn an_inner_allow_reaches_the_functions() {
    assert_eq!(App { x: 4 }.scaleX(), 8);
}
