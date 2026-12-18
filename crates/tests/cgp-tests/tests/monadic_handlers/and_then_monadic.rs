//! Composing `Computer` handlers through the **`and_then` monad**, the dual of
//! the `or_else` monad.
//!
//! `AndThenMonadic` treats `Result<T, E>` as a monad over its `Ok` value, as
//! `Result::and_then` and `?` do: chaining handlers passes each `Ok` result
//! into the next step and short-circuits on the first `Err`. The `increment`
//! computer here uses the ordinary convention (`Ok(next)` on success,
//! `Err("overflow")` on failure). Both `AndThen<IdentMonadic, ..>` (inside a
//! plain `PipeHandlers` chain) and the `PipeMonadic<AndThenMonadic, ..>`
//! combinator are exercised.
//!
//! See cgp-knowledge-base/cgp/concepts/monadic-handlers.md and
//! cgp-knowledge-base/cgp/reference/providers/monad_providers.md.

use cgp::extra::handler::{Computer, PipeHandlers};
use cgp::extra::monad::monadic::and_then::{AndThen, AndThenMonadic};
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;

#[cgp_computer]
pub fn increment(value: u8) -> Result<u8, &'static str> {
    value.checked_add(1).ok_or("overflow")
}

// Property: for all handlers `h` and inputs `r: Result`, `AndThen<IdentMonadic, h>` runs `h` on
// the `Ok` payload of `r` and passes the `Err` case through unchanged.
// Source: the knowledge base's *Bind providers*. The first two assertions pin the `increment`
// fixture that the later ones rely on.
#[test]
fn test_and_then_bind_runs_on_ok_and_passes_err() {
    let context = ();
    let code = PhantomData::<()>;

    assert_eq!(Increment::compute(&context, code, 1), Ok(2));
    assert_eq!(Increment::compute(&context, code, 255), Err("overflow"));

    assert_eq!(
        PipeHandlers::<Product![Increment, AndThen<IdentMonadic, Increment>]>::compute(
            &context, code, 1,
        ),
        Ok(3),
    );

    assert_eq!(
        PipeHandlers::<Product![Increment, AndThen<IdentMonadic, Increment>]>::compute(
            &context, code, 254,
        ),
        Err("overflow"),
    );

    assert_eq!(
        PipeHandlers::<Product![Increment, AndThen<IdentMonadic, Increment>]>::compute(
            &context, code, 255,
        ),
        Err("overflow"),
    );
}

// Property: for all handler lists `hs` and inputs `x`, `PipeMonadic<AndThenMonadic, hs>` runs
// each step on the previous step's `Ok` value and stops at its first `Err`.
// Source: the knowledge base's *Monad markers* table.
#[test]
fn test_pipe_and_then_continues_on_ok_and_stops_on_err() {
    let context = ();
    let code = PhantomData::<()>;

    assert_eq!(
        PipeMonadic::<AndThenMonadic, Product![Increment]>::compute(&context, code, 1),
        Ok(2),
    );

    assert_eq!(
        PipeMonadic::<AndThenMonadic, Product![Increment]>::compute(&context, code, 255),
        Err("overflow"),
    );

    assert_eq!(
        PipeMonadic::<AndThenMonadic, Product![Increment, Increment, Increment]>::compute(
            &context, code, 253
        ),
        Err("overflow"),
    );
}
