//! Composing `Computer` handlers through the **`or_else` monad**.
//!
//! `OrElseMonadic` treats `Result<T, E>` as a monad over its `Err` value, as
//! `Result::or_else` does: chaining handlers passes each `Err` result into the
//! next step and short-circuits on the first `Ok`. Here the `increment` computer
//! inverts the usual convention (it returns `Err(res)` on success so the `Ok`
//! value can carry the terminal "overflow" string), which makes the monad's
//! continue-on-`Err` behavior easy to observe. Both `OrElse<IdentMonadic, ..>`
//! (inside a plain `PipeHandlers` chain) and the `PipeMonadic<OrElseMonadic, ..>`
//! combinator are exercised.
//!
//! See cgp-knowledge-base/cgp/concepts/monadic-handlers.md and
//! cgp-knowledge-base/cgp/reference/providers/monad_providers.md.

use cgp::extra::handler::{Computer, PipeHandlers};
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::extra::monad::monadic::or_else::{OrElse, OrElseMonadic};
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;

#[cgp_computer]
pub fn increment(value: u8) -> Result<&'static str, u8> {
    match value.checked_add(1) {
        Some(res) => Err(res),
        None => Ok("overflow"),
    }
}

// Property: for all handlers `h` and inputs `r: Result`, `OrElse<IdentMonadic, h>` runs `h` on
// the `Err` payload of `r` and passes the `Ok` case through unchanged.
// Source: the knowledge base's *Bind providers*. The first two assertions pin the `increment`
// fixture that the later ones rely on.
#[test]
fn test_or_else_bind_runs_on_err_and_passes_ok() {
    let context = ();
    let code = PhantomData::<()>;

    assert_eq!(Increment::compute(&context, code, 1), Err(2));
    assert_eq!(Increment::compute(&context, code, 255), Ok("overflow"));

    assert_eq!(
        PipeHandlers::<Product![Increment, OrElse<IdentMonadic, Increment>]>::compute(
            &context, code, 1,
        ),
        Err(3),
    );

    assert_eq!(
        PipeHandlers::<Product![Increment, OrElse<IdentMonadic, Increment>]>::compute(
            &context, code, 254,
        ),
        Ok("overflow"),
    );

    assert_eq!(
        PipeHandlers::<Product![Increment, OrElse<IdentMonadic, Increment>]>::compute(
            &context, code, 255,
        ),
        Ok("overflow"),
    );
}

// Property: for all handler lists `hs` and inputs `x`, `PipeMonadic<OrElseMonadic, hs>` runs
// each step on the previous step's `Err` value and stops at its first `Ok`.
// Source: the knowledge base's *Monad markers* table.
#[test]
fn test_pipe_or_else_continues_on_err_and_stops_on_ok() {
    let context = ();
    let code = PhantomData::<()>;

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![Increment]>::compute(&context, code, 1),
        Err(2),
    );

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![Increment]>::compute(&context, code, 255),
        Ok("overflow"),
    );

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![Increment, Increment, Increment]>::compute(
            &context, code, 253
        ),
        Ok("overflow"),
    );
}
