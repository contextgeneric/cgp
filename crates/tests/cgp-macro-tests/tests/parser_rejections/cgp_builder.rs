//! `#[cgp_builder]` rejects each input that a composite does not take, with a spanned message: a
//! borrowing or typed receiver, each CGP attribute it excludes, an `#[implicit]` argument, a
//! missing or empty `#[use_builder]`, chains whose last names differ or mix named and unnamed last
//! steps, and a last step without a name in a composite without `#[finalize]`. The last test checks
//! the near misses, which the macro accepts.
//!
//! Property: for every excluded input, `cgp_builder` returns `Err` with the message its case pins;
//! for each near miss, it returns `Ok`.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_builder.md (Tests) for these failure
//! cases.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

fn cgp_builder(body: TokenStream) -> syn::Result<TokenStream> {
    cgp_macro_lib::cgp_builder(quote!(), body)
}

#[test]
fn rejects_a_borrowing_or_typed_receiver() {
    let message = "a `#[cgp_builder]` function takes `self` or `mut self` to continue a build, or \
                   no receiver to start one, since each step consumes the partial record";

    for (label, receiver) in [
        ("&self", quote!(&self)),
        ("&mut self", quote!(&mut self)),
        ("self: Box<Self>", quote!(self: Box<Self>)),
    ] {
        assert_macro_rejects_with(&format!("cgp_builder with {label}"), message, || {
            cgp_builder(quote! {
                #[use_builder(BuildConfig => Built)]
                pub fn build(#receiver) -> Built { todo!() }
            })
        });
    }
}

#[test]
fn rejects_each_excluded_attribute() {
    let cases = [
        (
            quote!(#[builder(config => build_config)]),
            "`#[builder]` makes a `#[cgp_fn]` function a builder step; a `#[cgp_builder]` \
             function chains steps with `#[use_builder]` instead; `#[cgp_builder]` does not take \
             it",
        ),
        (
            quote!(#[uses(HasName)]),
            "`#[uses]` adds a bound whose place among a composite's step outputs is unclear; \
             bound a named output in the `where` clause instead; `#[cgp_builder]` does not take \
             it",
        ),
        (
            quote!(#[extend(HasName)]),
            "`#[extend]` adds a supertrait whose place among a composite's step outputs is \
             unclear; `#[cgp_builder]` does not take it",
        ),
        (
            quote!(#[extend_where(Self: HasName)]),
            "`#[extend_where]` adds a bound whose place among a composite's step outputs is \
             unclear; bound a named output in the `where` clause instead; `#[cgp_builder]` does \
             not take it",
        ),
        (
            quote!(#[use_provider(P: Greeter)]),
            "`#[use_provider]` is not needed to chain builder steps; `#[cgp_builder]` does not \
             take it",
        ),
        (
            quote!(#[impl_generics(T)]),
            "`#[impl_generics]` is not needed to chain builder steps; `#[cgp_builder]` does not \
             take it",
        ),
        (
            quote!(#[handle_error]),
            "`#[handle_error]` rewrites calls through `self`, which a composite's first step \
             moves; `#[cgp_builder]` does not take it",
        ),
        (
            quote!(#[handle_log]),
            "`#[handle_log]` rewrites calls through `self`, which a composite's first step \
             moves; `#[cgp_builder]` does not take it",
        ),
    ];

    for (attribute, message) in cases {
        assert_macro_rejects_with(&format!("cgp_builder with {attribute}"), message, || {
            cgp_builder(quote! {
                #attribute
                #[use_builder(BuildConfig => Built)]
                pub fn build(self) -> Built { todo!() }
            })
        });
    }
}

#[test]
fn rejects_an_implicit_argument() {
    assert_macro_rejects_with(
        "cgp_builder with an #[implicit] argument",
        "a `#[cgp_builder]` function takes no `#[implicit]` arguments, since its first step moves \
         `self`; read the field in a step instead",
        || {
            cgp_builder(quote! {
                #[use_builder(BuildConfig => Built)]
                pub fn build(self, #[implicit] name: &str) -> Built { todo!() }
            })
        },
    );
}

#[test]
fn rejects_invalid_chains() {
    assert_macro_rejects_with(
        "cgp_builder without #[use_builder]",
        "a `#[cgp_builder]` function needs a `#[use_builder(...)]` attribute that declares the \
         builder steps its body calls",
        || {
            cgp_builder(quote!(
                pub fn build(self) -> u32 {
                    1
                }
            ))
        },
    );

    assert_macro_rejects_with(
        "cgp_builder with an empty #[use_builder]",
        "`#[use_builder]` needs at least one builder step, as in \
         `#[use_builder(BuildConfig => WithConfig)]`",
        || {
            cgp_builder(quote! {
                #[use_builder()]
                pub fn build(self) -> u32 { 1 }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_builder with differing last names",
        "every `#[use_builder]` chain must end at the same output, but this chain's last step \
         is named `Other` and the first chain's `Built`; give the last steps one name",
        || {
            cgp_builder(quote! {
                #[use_builder(BuildConfig => Built)]
                #[use_builder(BuildDefaultConfig => Other)]
                pub fn build(self) -> Built { todo!() }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_builder with named and unnamed last steps",
        "either every `#[use_builder]` chain names its last step's output with `=> Name`, or \
         none does; name the last step of each chain",
        || {
            cgp_builder(quote! {
                #[use_builder(BuildConfig => Built)]
                #[use_builder(BuildDefaultConfig)]
                pub fn build(self) -> Built { todo!() }
            })
        },
    );

    assert_macro_rejects_with(
        "cgp_builder with an unnamed last step and without #[finalize]",
        "the last `#[use_builder]` step needs a `=> Name`, which names the composite's output in \
         its return type, unless the composite has `#[finalize]`",
        || {
            cgp_builder(quote! {
                #[use_builder(BuildConfig)]
                pub fn build(self) -> App { todo!() }
            })
        },
    );
}

#[test]
fn accepts_the_near_miss_of_each_rejection() {
    // Near misses: `self`, `mut self`, and no receiver; an unnamed last step under `#[finalize]`;
    // two chains that share their last name; `#[use_type]` and a `where` clause; and a non-CGP
    // attribute that passes through.
    let accepted = [
        cgp_builder(quote! {
            #[use_builder(BuildConfig => Built)]
            pub fn build(self) -> Built { todo!() }
        }),
        cgp_builder(quote! {
            #[use_builder(BuildConfig => Built)]
            pub fn build(mut self) -> Built { todo!() }
        }),
        cgp_builder(quote! {
            #[finalize]
            #[use_builder(InitConfig)]
            pub fn build() -> Self { todo!() }
        }),
        cgp_builder(quote! {
            #[use_builder(BuildConfig => Built)]
            #[use_builder(BuildDefaultConfig => Built)]
            pub fn build(self) -> Built { todo!() }
        }),
        cgp_builder(quote! {
            #[use_type(HasErrorType.Error)]
            #[use_builder(BuildConfig => Built)]
            #[allow(clippy::needless_return)]
            pub fn build(self) -> Result<Built, Error> where Built: Clone { todo!() }
        }),
    ];

    for (index, result) in accepted.into_iter().enumerate() {
        if let Err(error) = result {
            panic!("near miss {index} was rejected: {error}");
        }
    }
}
