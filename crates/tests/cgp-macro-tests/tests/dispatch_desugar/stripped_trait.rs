//! The trait that `extract_dispatch` returns: the input with every `#[dispatch]` removed and
//! nothing else changed, so `#[derive_dispatch]` changes no other generated item.

use quote::{ToTokens, quote};

use super::{extract, parse_trait};

// Property: for all accepted traits, the stripped trait equals the same trait written without
//   any `#[dispatch]` marker, so the consumer trait, the provider trait, and every other
//   generated item are the same as without `#[derive_dispatch]`.
// Inputs: a trait with a supertrait, a bound on `T`, a `where` clause, an associated type, a
//   default method body, a method generic, another attribute on the marked argument and on an
//   unmarked one, and the marker on the receiver in a second trait; these are the parts a marker
//   removal could disturb.
#[test]
fn removes_only_the_markers() {
    let cases = [
        (
            quote! {
                pub trait CanEncode<T: Clone>: Sized where T: Send {
                    type Output;

                    fn encode<'a, V>(&self, #[allow(unused)] #[dispatch] value: &'a T, #[allow(unused)] extra: V) -> u8;

                    fn size(&self, #[dispatch] value: &T) -> usize { 0 }
                }
            },
            quote! {
                pub trait CanEncode<T: Clone>: Sized where T: Send {
                    type Output;

                    fn encode<'a, V>(&self, #[allow(unused)] value: &'a T, #[allow(unused)] extra: V) -> u8;

                    fn size(&self, value: &T) -> usize { 0 }
                }
            },
        ),
        (
            quote! {
                pub trait HasArea {
                    fn area(#[dispatch] &self) -> f64;
                }
            },
            quote! {
                pub trait HasArea {
                    fn area(&self) -> f64;
                }
            },
        ),
    ];

    for (input, expected) in cases {
        let (stripped, _) = extract(input, &[]);

        assert_eq!(
            stripped.to_token_stream().to_string(),
            parse_trait(expected).to_token_stream().to_string(),
        );
    }
}
