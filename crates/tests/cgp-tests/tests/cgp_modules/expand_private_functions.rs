//! The canonical expansion of a module's private functions: they go into a private trait whose
//! supertrait is the module trait, and its impl repeats the module's bounds without
//! `Self: Counters`, so the public and the private functions call each other.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp_macro_test_util::snapshot_cgp_module;

snapshot_cgp_module! {
    #[cgp_module]
    pub mod counters {
        /// Adds the base to the context's start, through the private helper.
        pub fn count(&self, #[implicit] start: u32) -> u32 {
            self.step(start)
        }

        /// The step each count adds.
        pub fn base(&self) -> u32 {
            1
        }

        fn step(&self, value: u32) -> u32 {
            value + self.base()
        }
    }

    // Shows: `Counters` declares `count` and `base`; `__CountersPrivate: Counters` declares `step`;
    //   both impls carry the same `HasField` bound on `start`, and neither carries
    //   `Self: Counters`.
    expand_module_private_functions(output) {
        insta::assert_snapshot!(output, @"
        mod counters {
            ///The trait for the `counters` module.
            pub trait Counters {
                /// Adds the base to the context's start, through the private helper.
                fn count(&self) -> u32;
                /// The step each count adds.
                fn base(&self) -> u32;
            }
            impl<__Context__> Counters for __Context__
            where
                Self: HasField<
                    Symbol<5, Chars<'s', Chars<'t', Chars<'a', Chars<'r', Chars<'t', Nil>>>>>>,
                    Value = u32,
                >,
            {
                fn count(&self) -> u32 {
                    let start: u32 = ::core::clone::Clone::clone(
                        HasField::get_field(
                            self,
                            ::core::marker::PhantomData::<
                                Symbol<
                                    5,
                                    Chars<
                                        's',
                                        Chars<'t', Chars<'a', Chars<'r', Chars<'t', Nil>>>>,
                                    >,
                                >,
                            >,
                        ),
                    );
                    self.step(start)
                }
                fn base(&self) -> u32 {
                    1
                }
            }
            ///The private functions of the `counters` module.
            trait __CountersPrivate: Counters {
                ///The `step` operation.
                fn step(&self, value: u32) -> u32;
            }
            impl<__Context__> __CountersPrivate for __Context__
            where
                Self: HasField<
                    Symbol<5, Chars<'s', Chars<'t', Chars<'a', Chars<'r', Chars<'t', Nil>>>>>>,
                    Value = u32,
                >,
            {
                fn step(&self, value: u32) -> u32 {
                    value + self.base()
                }
            }
        }
        pub use counters::*;
        ")
    }
}
