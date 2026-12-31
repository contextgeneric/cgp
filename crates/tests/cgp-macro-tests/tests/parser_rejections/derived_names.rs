//! Each macro that names an item after a function, a module, or a method rejects a name that gives
//! none in PascalCase, such as `_2d`, and says how to give one.
//!
//! See cgp-knowledge-base/cgp/implementation/framework.md#derived-names.

use proc_macro2::TokenStream;
use quote::quote;

use super::assert_macro_rejects_with;

type MacroEntrypoint = fn(TokenStream, TokenStream) -> syn::Result<TokenStream>;

#[test]
fn rejects_a_name_that_gives_no_item_name() {
    let cases: [(&str, MacroEntrypoint, TokenStream, &str); 6] = [
        (
            "cgp_fn",
            cgp_macro_lib::cgp_fn,
            quote!(
                fn _2d(&self) {}
            ),
            "name the trait in the attribute, as `#[cgp_fn(Name)]`",
        ),
        (
            "cgp_module",
            cgp_macro_lib::cgp_module,
            quote!(
                pub mod _2d {}
            ),
            "name the trait in the attribute, as `#[cgp_module(Name)]`",
        ),
        (
            "cgp_builder",
            cgp_macro_lib::cgp_builder,
            quote!(
                pub fn _2d(self) -> u32 {
                    1
                }
            ),
            "name the trait in the attribute, as `#[cgp_builder(Name)]`",
        ),
        (
            "cgp_computer",
            cgp_macro_extra_lib::cgp_computer,
            quote!(
                fn _2d(value: u32) -> u32 {
                    value
                }
            ),
            "name the provider in the attribute, as `#[cgp_computer(Name)]`",
        ),
        (
            "cgp_producer",
            cgp_macro_extra_lib::cgp_producer,
            quote!(
                fn _2d() -> u32 {
                    1
                }
            ),
            "name the provider in the attribute, as `#[cgp_producer(Name)]`",
        ),
        (
            "builder",
            cgp_macro_lib::cgp_fn,
            quote!(
                #[builder(size => _2d)]
                fn make_size(&self) -> u32 {
                    1
                }
            ),
            "give the step's method another name",
        ),
    ];

    for (label, run, item, remedy) in cases {
        assert_macro_rejects_with(
            label,
            &format!("`_2d` gives no name in PascalCase; {remedy}"),
            || run(quote!(), item),
        );
    }
}
