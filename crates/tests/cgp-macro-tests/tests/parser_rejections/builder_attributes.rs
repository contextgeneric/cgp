//! The hosts of CGP's function macros reject the builder attributes they do not take, each with
//! a spanned message: a second `#[builder]` on a function, a malformed `#[builder]`, `#[finalize]`
//! with arguments, `#[use_builder]` and `#[finalize]` on `#[cgp_fn]`, any builder attribute on a
//! `#[cgp_module]` module, `#[builder]` on a private module function, a second `#[builder]` and a
//! consuming source on a public module function, `#[use_builder]` on a module function, and each
//! builder attribute on `#[cgp_impl]`. The last test checks the near misses, which the macros
//! accept.
//!
//! Property: for every placement of a builder attribute that the design excludes, the host returns
//! `Err` with the message its case pins. For each near miss, it returns `Ok`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md (Tests) for these failure
//! cases.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

fn cgp_fn(body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_fn(quote!(), body)
}

fn cgp_module(body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_module(quote!(), body)
}

#[test]
fn rejects_a_second_builder_on_a_function() {
    assert_macro_rejects_with(
        "cgp_fn with two #[builder]",
        "a function takes one `#[builder]`, which names one builder step",
        || {
            cgp_fn(quote! {
                #[builder(config => build_config)]
                #[builder(config => build_config_again)]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );
}

#[test]
fn rejects_a_builder_without_its_arrow() {
    assert_macro_rejects_with("cgp_fn with #[builder(config)]", "expected `=>`", || {
        cgp_fn(quote! {
            #[builder(config)]
            pub fn load_config(&self) -> u32 { 1 }
        })
    });
}

#[test]
fn rejects_a_builder_without_a_field_name() {
    assert_macro_rejects_with(
        "cgp_fn with #[builder(=> build_config)]",
        "`#[builder]` takes a field name or `..`, then `=>` and the builder method's name, as \
         in `#[builder(config => build_config)]`",
        || {
            cgp_fn(quote! {
                #[builder(=> build_config)]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );
}

#[test]
fn rejects_the_composite_attributes_on_cgp_fn() {
    assert_macro_rejects_with(
        "cgp_fn with #[use_builder]",
        "`#[use_builder]` declares the steps of a `#[cgp_builder]` function; `#[cgp_fn]` does \
         not take it",
        || {
            cgp_fn(quote! {
                #[use_builder(BuildConfig => WithConfig)]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_fn with #[finalize]",
        "`#[finalize]` finishes a `#[cgp_builder]` function's build; `#[cgp_fn]` does not take it",
        || {
            cgp_fn(quote! {
                #[finalize]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_fn with #[finalize(now)]",
        "`#[finalize]` takes no arguments",
        || {
            cgp_fn(quote! {
                #[finalize(now)]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );
}

#[test]
fn rejects_builder_attributes_on_a_module() {
    assert_macro_rejects_with(
        "cgp_module with #[builder] on the module",
        "`#[builder]` makes one function a builder step, so it goes on a `pub` function of the \
         module, not on the module",
        || {
            cgp_module(quote! {
                #[builder(config => build_config)]
                pub mod setup {
                    pub fn load_config(&self) -> u32 { 1 }
                }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_module with #[use_builder] on the module",
        "`#[use_builder]` declares the steps of a `#[cgp_builder]` function; `#[cgp_module]` \
         does not take it",
        || {
            cgp_module(quote! {
                #[use_builder(BuildConfig)]
                pub mod setup {
                    pub fn load_config(&self) -> u32 { 1 }
                }
            })
        },
    );
}

#[test]
fn rejects_builder_attributes_on_module_functions() {
    assert_macro_rejects_with(
        "cgp_module with #[builder] on a private function",
        "`#[builder]` generates a public builder trait, so it goes on a `pub` function of the \
         module; a private function belongs to the module's private trait",
        || {
            cgp_module(quote! {
                pub mod setup {
                    #[builder(config => build_config)]
                    fn load_config(&self) -> u32 { 1 }
                }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_module with two #[builder] on a function",
        "a function takes one `#[builder]`, which names one builder step",
        || {
            cgp_module(quote! {
                pub mod setup {
                    #[builder(config => build_config)]
                    #[builder(size => build_size)]
                    pub fn load_config(&self) -> u32 { 1 }
                }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_module #[builder] on a function that takes self",
        "a builder step's source takes `&self` or `&mut self`, since a source that takes `self` \
         would consume the partial record before the step inserts its value",
        || {
            cgp_module(quote! {
                pub mod setup {
                    #[builder(config => build_config)]
                    pub fn load_config(self) -> u32 { 1 }
                }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_module with #[use_builder] on a function",
        "`#[use_builder]` belongs to a `#[cgp_builder]` function; a `#[cgp_module]` function \
         does not take it",
        || {
            cgp_module(quote! {
                pub mod setup {
                    #[use_builder(BuildConfig)]
                    pub fn load_config(&self) -> u32 { 1 }
                }
            })
        },
    );
}

#[test]
fn rejects_each_builder_attribute_on_cgp_impl() {
    for (name, attribute) in [
        ("builder", quote!(#[builder(config => build_config)])),
        ("use_builder", quote!(#[use_builder(BuildConfig)])),
        ("finalize", quote!(#[finalize])),
    ] {
        assert_macro_rejects_with(
            &format!("cgp_impl with #[{name}]"),
            &format!(
                "`#[{name}]` does not apply to a `#[cgp_impl]` provider; a builder step comes \
                 from a `#[cgp_fn]` or a `pub` `#[cgp_module]` function, and a composite from \
                 `#[cgp_builder]`"
            ),
            || {
                cgp_macro_lib::cgp_impl(
                    quote!(new GreetHello),
                    quote! {
                        #attribute
                        impl Greeter {
                            fn greet(&self) {}
                        }
                    },
                )
            },
        );
    }
}

#[test]
fn rejects_each_excluded_step_source() {
    assert_macro_rejects_with(
        "cgp_fn #[builder] on a source that takes self",
        "a builder step's source takes `&self` or `&mut self`, since a source that takes `self` \
         would consume the partial record before the step inserts its value",
        || {
            cgp_fn(quote! {
                #[builder(config => build_config)]
                pub fn load_config(self) -> u32 { 1 }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_fn #[builder] on a one-argument Result",
        "a builder step reads a `Result` return type as `Result<T, E>`; write both type \
         arguments, since an alias such as `anyhow::Result<T>` hides the error type",
        || {
            cgp_fn(quote! {
                #[builder(config => build_config)]
                pub fn load_config(&self) -> anyhow::Result<u32> { Ok(1) }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_fn #[builder] naming the source function",
        "the builder method `load_config` takes the name of its source function, which would \
         make a call to `load_config` ambiguous; name the builder method differently, as in \
         `build_load_config`",
        || {
            cgp_fn(quote! {
                #[builder(config => load_config)]
                pub fn load_config(&self) -> u32 { 1 }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_fn #[builder] on a source without a return type",
        "a builder step needs a return type, the value it inserts into the record",
        || {
            cgp_fn(quote! {
                #[builder(config => build_config)]
                pub fn load_config(&self) {}
            })
        },
    );
}

#[test]
fn accepts_the_near_miss_of_each_rejection() {
    // Near misses: one `#[builder]` of each target form on `#[cgp_fn]`, a raw field name, and
    // `#[builder]` on a public module function.
    let accepted = [
        cgp_fn(quote! {
            #[builder(config => build_config)]
            pub fn load_config(&self) -> u32 { 1 }
        }),
        cgp_fn(quote! {
            #[builder(.. => build_storage)]
            pub fn open_storage(&self) -> u32 { 1 }
        }),
        cgp_fn(quote! {
            #[builder(0 => build_first)]
            pub fn first(&self) -> u32 { 1 }
        }),
        cgp_fn(quote! {
            #[builder(r#type => build_type)]
            pub fn kind(&self) -> u32 { 1 }
        }),
        cgp_module(quote! {
            pub mod setup {
                #[builder(config => build_config)]
                pub fn load_config(&self) -> u32 { 1 }
            }
        }),
    ];

    for (index, result) in accepted.into_iter().enumerate() {
        if let Err(error) = result {
            panic!("near miss {index} was rejected: {error}");
        }
    }
}
