//! `HandleErrorAttribute::desugar_body` joins the attribute's listed source errors with the bounds
//! of the body's magic methods, and `HandleErrorAttribute::desugar_impl_items` joins the bounds of
//! a `#[cgp_impl]` block's methods, so a host gets one ordered list without duplicates.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/handle_error.md.

use cgp_macro_core::types::attributes::HandleErrorAttribute;
use cgp_macro_core::visitors::QualifiedSelf;
use quote::ToTokens;
use syn::{Block, ItemFn, ItemImpl, parse_quote, parse_str};

use super::{message_bound, raise_bound};

// Property: the postcondition of `desugar_body`: the listed source errors' bounds come first, in
// the attribute's order, then the body's bounds not already among them, each once.
// Relies on: the second postcondition of `desugar_error_handlers` for the body's own order
// (`bound_order.rs`).
// Concern: a source type both listed in the attribute and named in a turbofish could appear twice,
// or move from the attribute's position to the body's.
// Handled: `desugar_body` starts from the listed bounds and appends each body bound only when
// it is not already among them.
#[test]
fn listed_bounds_come_first_and_body_bounds_join_once() {
    let attribute: HandleErrorAttribute = parse_str("A, B").unwrap();
    let mut item_fn: ItemFn = parse_quote! {
        fn f(&self) {
            let c = load().raise_error::<C>();
            let b = load().raise_error::<B>();
            let a = load().raise_and_wrap_error::<A>("again");
        }
    };
    let receiver = item_fn.sig.receiver().cloned();
    let body: &mut Block = &mut item_fn.block;

    let bounds = attribute
        .desugar_body(&QualifiedSelf::SelfType, receiver.as_ref(), body)
        .unwrap();
    let bounds: Vec<String> = bounds
        .iter()
        .map(|bound| bound.to_token_stream().to_string())
        .collect();

    assert_eq!(
        bounds,
        vec![
            raise_bound(quote::quote!(A), true),
            raise_bound(quote::quote!(B), true),
            raise_bound(quote::quote!(C), true),
            message_bound("CanWrapError", true),
        ],
    );
}

// Property: the postcondition of `desugar_impl_items`: the bounds of every method, in the methods'
// order, each once, with each method desugared under its own receiver.
// Relies on: the postcondition of `desugar_body` for each method's own bounds.
// Reaches: both methods raise `A`, but the first has a receiver and the second has none, so the
// first needs `CanRaiseErrorWithContext<A>` and the second `CanRaiseError<A>` and the plain
// message bound; the `const` item is not a method and is left alone.
#[test]
fn impl_items_join_their_methods_bounds_once() {
    let attribute: HandleErrorAttribute = parse_str("").unwrap();
    let mut item_impl: ItemImpl = parse_quote! {
        impl Runner {
            const LIMIT: u32 = 3;

            fn run(&self) {
                let a = load().raise_error::<A>();
            }

            fn rerun() {
                let a = load().raise_error::<A>();
                let b = load().wrap_error("again");
            }
        }
    };

    let bounds = attribute
        .desugar_impl_items(&QualifiedSelf::SelfType, &mut item_impl.items)
        .unwrap();
    let bounds: Vec<String> = bounds
        .iter()
        .map(|bound| bound.to_token_stream().to_string())
        .collect();

    assert_eq!(
        bounds,
        vec![
            raise_bound(quote::quote!(A), true),
            raise_bound(quote::quote!(A), false),
            message_bound("CanWrapError", false),
        ],
    );
}

// Property: the postconditions of `desugar_body` and `desugar_impl_items` together: a listed source
// error gives each method the raise bound of its own receiver, so a block that mixes methods with
// and without a receiver needs both bounds, each once.
// Relies on: the postcondition of `desugar_body` for each method's listed bounds.
// Reaches: `run` has a receiver and `rerun` has none, and neither body raises, so every bound comes
// from the attribute's list.
#[test]
fn listed_bounds_follow_each_methods_receiver() {
    let attribute: HandleErrorAttribute = parse_str("E").unwrap();
    let mut item_impl: ItemImpl = parse_quote! {
        impl Runner {
            fn run(&self) {}

            fn again(&self) {}

            fn rerun() {}
        }
    };

    let bounds = attribute
        .desugar_impl_items(&QualifiedSelf::SelfType, &mut item_impl.items)
        .unwrap();
    let bounds: Vec<String> = bounds
        .iter()
        .map(|bound| bound.to_token_stream().to_string())
        .collect();

    assert_eq!(
        bounds,
        vec![
            raise_bound(quote::quote!(E), true),
            raise_bound(quote::quote!(E), false),
        ],
    );
}
