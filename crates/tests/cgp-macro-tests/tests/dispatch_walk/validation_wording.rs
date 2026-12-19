//! `validate_dispatch` on the trait shapes that no walk can serve, worded for each macro:
//! `#[derive_dispatch]`'s messages keep the text that `parser_rejections/derive_dispatch.rs`
//! pins, and `#[cgp_auto_dispatch]`'s name that attribute and the receiver, never `#[dispatch]`.

use cgp_macro_core::types::dispatch::{
    DispatchForm, DispatchMacro, DispatchMethodRecord, DispatchPosition, DispatchRecords,
    DispatchTarget, validate_dispatch,
};
use proc_macro2::TokenStream;
use quote::quote;

use super::{ident, parse_trait};

/// The records of a receiver-dispatched trait whose methods `names` each take `&self`, with the
/// trait's own associated types `associated_types`, as either macro records them.
fn records_at_receivers(names: &[&str], associated_types: &[&str]) -> DispatchRecords {
    DispatchRecords {
        target: DispatchTarget::Receiver,
        methods: names
            .iter()
            .map(|name| DispatchMethodRecord {
                ident: ident(name),
                position: DispatchPosition::Receiver,
                form: DispatchForm::Ref(None),
            })
            .collect(),
        associated_types: associated_types.iter().map(|name| ident(name)).collect(),
        imported_types: Vec::new(),
    }
}

/// The message `validate_dispatch` gives the trait `tokens` under `macro_`, or `None` when it
/// accepts the trait.
fn message(
    tokens: TokenStream,
    records: &DispatchRecords,
    macro_: DispatchMacro,
) -> Option<String> {
    validate_dispatch(&parse_trait(tokens), records, macro_)
        .err()
        .map(|error| error.to_string())
}

// Property: for each rejected shape of a receiver-dispatched trait, `validate_dispatch` gives
//   `#[derive_dispatch]` the message that `parser_rejections/derive_dispatch.rs` pins, and
//   `#[cgp_auto_dispatch]` the same check worded with its own attribute and with "the
//   receiver" for the dispatched value.
// Inputs: an associated const, `Self` in an argument, `Self` in the return type, a supertrait's
//   type projected on `Self`, and `Self` in an associated type's bounds: every check that a
//   receiver-dispatched trait can fail.
#[test]
fn words_each_rejection_for_its_macro() {
    let cases = [
        (
            quote! {
                pub trait HasArea {
                    const SIZE: usize;
                    fn area(&self) -> f64;
                }
            },
            records_at_receivers(&["area"], &[]),
            "`#[derive_dispatch]` cannot serve a trait with an associated const, since nothing \
             makes the variants agree on its value",
            "`#[cgp_auto_dispatch]` cannot serve a trait with an associated const, since nothing \
             makes the variants agree on its value",
        ),
        (
            quote! {
                pub trait HasArea {
                    fn merge(&self, other: &Self) -> f64;
                }
            },
            records_at_receivers(&["merge"], &[]),
            "the method `merge`'s signature names the dispatched type `Self` outside the \
             `#[dispatch]` value, which a variant's payload could not satisfy",
            "the method `merge`'s signature names the dispatched type `Self` outside the \
             receiver, which a variant's payload could not satisfy",
        ),
        (
            quote! {
                pub trait HasArea {
                    fn double(&self) -> Self;
                }
            },
            records_at_receivers(&["double"], &[]),
            "the method `double`'s signature names the dispatched type `Self` outside the \
             `#[dispatch]` value, which a variant's payload could not satisfy",
            "the method `double`'s signature names the dispatched type `Self` outside the \
             receiver, which a variant's payload could not satisfy",
        ),
        (
            quote! {
                pub trait HasArea: HasErrorType {
                    fn area(&self) -> Result<f64, Self::Error>;
                }
            },
            records_at_receivers(&["area"], &[]),
            "the method `area`'s signature projects a supertrait's associated type on `Self` by \
             hand; import it with `#[use_type]`, so `#[derive_dispatch]` can require each payload \
             to share it",
            "the method `area`'s signature projects a supertrait's associated type on `Self`, \
             which `#[cgp_auto_dispatch]` cannot require each payload to share",
        ),
        (
            quote! {
                pub trait HasArea {
                    type Unit: From<Self>;
                    fn area(&self) -> Self::Unit;
                }
            },
            records_at_receivers(&["area"], &["Unit"]),
            "an associated type's bounds names the dispatched type `Self` outside the \
             `#[dispatch]` value, which a variant's payload could not satisfy",
            "an associated type's bounds names the dispatched type `Self` outside the receiver, \
             which a variant's payload could not satisfy",
        ),
    ];

    for (tokens, records, derive, auto) in cases {
        assert_eq!(
            message(tokens.clone(), &records, DispatchMacro::DeriveDispatch).as_deref(),
            Some(derive),
            "`#[derive_dispatch]`'s message for `{tokens}`",
        );
        assert_eq!(
            message(tokens.clone(), &records, DispatchMacro::AutoDispatch).as_deref(),
            Some(auto),
            "`#[cgp_auto_dispatch]`'s message for `{tokens}`",
        );
    }
}

// Property: `validate_dispatch` accepts, under either macro, a trait whose dispatched type
//   appears only in the marked receiver, with its own associated type named through `Self`.
// Inputs: a borrowed and a mutable receiver beside other arguments, and `Self::Unit` in a
//   return type, which projects the trait's own associated type rather than a supertrait's.
#[test]
fn accepts_a_trait_that_names_the_dispatched_type_only_in_the_receiver() {
    let tokens = quote! {
        pub trait HasArea {
            type Unit: Clone;
            fn area(&self, scale: f64) -> Self::Unit;
            fn grow(&mut self, by: f64);
        }
    };
    let records = records_at_receivers(&["area", "grow"], &["Unit"]);

    for macro_ in [DispatchMacro::DeriveDispatch, DispatchMacro::AutoDispatch] {
        assert_eq!(
            message(tokens.clone(), &records, macro_),
            None,
            "{} accepts the trait",
            macro_.attribute()
        );
    }
}

// Property: the postcondition of `validate_dispatch` names the first place in its order: an
//   associated const before any method, and a method's signature before an associated type's
//   bounds.
// Inputs: one trait with all three problems, and the same trait without its const.
#[test]
fn names_the_first_problem_in_order() {
    let with_const = quote! {
        pub trait HasArea {
            type Unit: From<Self>;
            fn merge(&self, other: &Self) -> f64;
            const SIZE: usize;
        }
    };
    let without_const = quote! {
        pub trait HasArea {
            type Unit: From<Self>;
            fn merge(&self, other: &Self) -> f64;
        }
    };
    let records = records_at_receivers(&["merge"], &["Unit"]);
    let macro_ = DispatchMacro::AutoDispatch;

    assert!(
        message(with_const, &records, macro_)
            .is_some_and(|message| message.contains("associated const")),
        "the associated const comes first"
    );
    assert!(
        message(without_const, &records, macro_)
            .is_some_and(|message| message.starts_with("the method `merge`'s signature")),
        "a method's signature comes before an associated type's bounds"
    );
}

// Property: under `#[cgp_auto_dispatch]`, `validate_dispatch` accepts a method's `where` predicate
//   exactly when it is `Self: Sized` or names no `Self`; `#[derive_dispatch]`, whose walk drops the
//   receiver's context argument, rejects every `Self` in a method's bounds.
// Inputs: `Self: Sized`, and the nearest predicates that are not it: `Self: ?Sized`,
//   `Self: Sized + Clone`, `Self: Clone`, and a `for<'a>` predicate on `Self`.
#[test]
fn accepts_only_self_sized_in_a_plain_traits_method_bounds() {
    let bounds_message = "the method `name`'s bounds names the dispatched type `Self` outside the \
                          receiver, which a variant's payload could not satisfy";
    let cases = [
        (quote!(Self: Sized), None),
        (quote!(Self: ?Sized), Some(bounds_message)),
        (quote!(Self: Sized + Clone), Some(bounds_message)),
        (quote!(Self: Clone), Some(bounds_message)),
        (quote!(for<'a> Self: Sized), Some(bounds_message)),
    ];
    let records = records_at_receivers(&["name"], &[]);

    for (predicate, auto) in cases {
        let tokens = quote! {
            pub trait HasName {
                fn name(&self) -> u8 where #predicate;
            }
        };

        assert_eq!(
            message(tokens.clone(), &records, DispatchMacro::AutoDispatch).as_deref(),
            auto,
            "`#[cgp_auto_dispatch]` on `where {predicate}`",
        );
        assert!(
            message(tokens, &records, DispatchMacro::DeriveDispatch)
                .is_some_and(|message| message.starts_with("the method `name`'s bounds")),
            "`#[derive_dispatch]` rejects `where {predicate}`",
        );
    }
}
