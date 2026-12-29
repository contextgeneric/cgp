//! The borrowed members of the handler family over an unsized input, such as `str` and a slice, as
//! the promotion steps serve them. `unsized_input_wiring.rs` wires such an input.
//!
//! See cgp-knowledge-base/cgp/reference/components/computer.md and
//! cgp-knowledge-base/cgp/reference/providers/handler_combinators.md.

use cgp::core::error::ErrorOnly;
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerRef, Computer, ComputerRef, Handler, HandlerRef, PromoteRef,
    TryComputer, TryComputerRef,
};
use cgp::prelude::*;
use futures::executor::block_on;

type App = ErrorOnly<String>;

const CODE: PhantomData<()> = PhantomData;

#[cgp_computer]
fn text_len(text: &str) -> usize {
    text.len()
}

#[cgp_computer]
fn sum_bytes(bytes: &[u8]) -> u32 {
    bytes.iter().map(|byte| u32::from(*byte)).sum()
}

// Property: for all texts `t`, a function over `&str` serves each borrowed member with the input
//   `str`, and gives what the function gives for `t`.
// Relies on: the entries of `PromoteComputer`, each of which ends in `PromoteRef`.
#[test]
fn a_function_over_a_text_serves_the_borrowed_members() {
    let app = App::default();

    for text in ["", "abc"] {
        let expected = text.len();

        assert_eq!(TextLen::compute_ref(&app, CODE, text), expected);
        assert_eq!(TextLen::try_compute_ref(&app, CODE, text), Ok(expected));
        assert_eq!(
            block_on(TextLen::compute_async_ref(&app, CODE, text)),
            expected,
        );
        assert_eq!(
            block_on(TextLen::handle_ref(&app, CODE, text)),
            Ok(expected),
        );
    }
}

// Property: for all owned inputs that dereference to a text or a slice, `PromoteRef` over a
//   provider of the borrowed member gives, for each owned member, what the function gives.
#[test]
fn promote_ref_hands_over_what_an_owned_input_dereferences_to() {
    let app = App::default();
    let text = || "abc".to_owned();

    assert_eq!(PromoteRef::<TextLen>::compute(&app, CODE, text()), 3);
    assert_eq!(
        PromoteRef::<TextLen>::try_compute(&app, CODE, text()),
        Ok(3)
    );
    assert_eq!(
        block_on(PromoteRef::<TextLen>::compute_async(&app, CODE, text())),
        3,
    );
    assert_eq!(
        block_on(PromoteRef::<TextLen>::handle(&app, CODE, text())),
        Ok(3),
    );

    assert_eq!(
        PromoteRef::<SumBytes>::compute(&app, CODE, vec![1u8, 2, 3]),
        6,
    );
}
