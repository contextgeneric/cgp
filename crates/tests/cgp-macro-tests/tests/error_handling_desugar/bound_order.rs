//! The bounds come in the order of the calls that need them, each once, whatever the run.

use cgp_macro_core::visitors::QualifiedSelf;
use quote::quote;

use super::{desugar, message_bound, raise_bound};

// Property: the second postcondition of `desugar_error_handlers`: the bounds follow the order of
// the calls that need them, a call after the calls in its receiver and arguments, once each.
// Concern: an earlier draft of the visitor collected the bounds in a `HashSet`, whose order changed
// between runs, so a snapshot of the `where` clause failed at random; the expected order here is
// unique.
// Handled: the visitor keeps the bounds in a `Vec` and adds each one only when it is absent.
#[test]
fn bounds_follow_the_calls_in_order_without_duplicates() {
    let body = quote!({
        let a = load().raise_error::<A>();
        let b = load().wrap_error("first");
        let c = load().raise_error::<B>();
        let d = load().raise_and_wrap_error::<A>("again");
        let e = load()
            .raise_error::<C>()
            .wrap_error("{:?}", other().raise_error::<D>());
        raise_error!("last")
    });

    let (_, bounds) = desugar(&QualifiedSelf::SelfType, "&self", body);

    assert_eq!(
        bounds,
        vec![
            raise_bound(quote!(A), true),
            message_bound("CanWrapError", true),
            raise_bound(quote!(B), true),
            raise_bound(quote!(C), true),
            raise_bound(quote!(D), true),
            message_bound("CanRaiseError", true),
        ],
    );
}
