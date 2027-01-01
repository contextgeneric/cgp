//! A bare `Self` in a module type's body is a mention of the context, which the module type then
//! captures; `Self` as the head of a longer path is not.

use cgp_macro_core::types::cgp_module::collect_type_mentions;
use syn::{Item, parse_quote};

use super::{idents, mentions};

// Concern: `Self` is a keyword, so a body that names the context only as `PhantomData<Self>` could
//   escape the mentions, leave its type without `Context`, and fail with `E0091` although the
//   author's decision lets `Self` stand for the context.
// Handled: the module passes `Self` among `params`, and `collect_type_mentions` counts a bare,
//   single-segment `Self` as it counts a bare alias.
// Property: for all module types whose bodies name a bare `Self`, the mentions hold `Self`; a
//   path that starts with `Self`, such as `Self::Amount`, adds no mention of it.
// Inputs: `Self` nested in `PhantomData` beside a module generic, `Self` in a variant's payload,
//   and a field of `Self::Amount`; the expected mentions follow the module-generics design's
//   "Which types capture".
#[test]
fn bare_self_mentions_the_context() {
    let params = idents(&["Self", "Currency", "T"]);
    let module_types = idents(&["Wrapper", "Either"]);

    let cases: Vec<(Item, _)> = vec![
        (
            parse_quote!(
                pub struct Wrapper {
                    pub inner: T,
                    pub context: PhantomData<(Self, Currency)>,
                }
            ),
            mentions("Wrapper", &["Self", "T", "Currency"], &[]),
        ),
        (
            parse_quote!(
                pub enum Either {
                    Left(Wrapper),
                    Right(PhantomData<Self>),
                }
            ),
            mentions("Either", &["Self"], &["Wrapper"]),
        ),
        (
            parse_quote!(
                pub struct Projected {
                    pub amount: Self::Amount,
                }
            ),
            mentions("Projected", &[], &[]),
        ),
    ];

    for (item, expected) in cases {
        let actual = collect_type_mentions(&item, &params, &module_types);
        assert_eq!(
            actual.as_ref(),
            Some(&expected),
            "mentions of {}",
            quote::quote!(#item)
        );
    }
}
