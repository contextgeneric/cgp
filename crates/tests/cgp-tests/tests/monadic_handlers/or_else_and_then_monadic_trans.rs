//! The `or_else` monad's **transformer** `OrElseMonadicTrans<Inner>` stacked
//! over the `and_then` monad, composing handlers whose output is a nested
//! `Result<Result<..>, ..>`.
//!
//! Each handler returns `Result<Result<(), u8>, &'static str>`. Stacking the
//! `or_else` monad over `AndThenMonadic` lets the outer `and_then` layer stop
//! the whole chain on an outer `Err`, while the inner `or_else` layer continues
//! on an inner `Err` and stops on an inner `Ok`. The same pipeline is then
//! driven three ways to show the monadic handler works across the handler
//! family: the synchronous infallible `compute`, the fallible `try_compute` (via
//! a plain `OrElseMonadic` over an `ErrorOnly` context), and the async `handle`
//! (blocked on with `futures::executor::block_on`).
//!
//! See cgp-knowledge-base/cgp/concepts/monadic-handlers.md and
//! cgp-knowledge-base/cgp/reference/providers/monad_providers.md.

use cgp::core::error::ErrorOnly;
use cgp::extra::handler::{Computer, Handler, TryComputer};
use cgp::extra::monad::monadic::and_then::AndThenMonadic;
use cgp::extra::monad::monadic::or_else::{OrElseMonadic, OrElseMonadicTrans};
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;
use futures::executor::block_on;

#[cgp_computer]
pub fn return_ok_ok(_value: u8) -> Result<Result<(), u8>, &'static str> {
    Ok(Ok(()))
}

#[cgp_computer]
pub fn return_ok_err(value: u8) -> Result<Result<(), u8>, &'static str> {
    Ok(Err(value))
}

#[cgp_computer]
pub fn return_err(_value: u8) -> Result<Result<(), u8>, &'static str> {
    Err("error")
}

// Property: for all handler lists `hs` over outputs `Result<Result<T, E1>, E2>`,
// `PipeMonadic<OrElseMonadicTrans<AndThenMonadic>, hs>` stops on an outer `Err`, stops on an
// inner `Ok`, and runs the next step on the `E1` of an `Ok(Err(e1))`. For a context whose error
// type is `E2`, `PipeMonadic<OrElseMonadic, hs>`'s `try_compute` and `handle` apply the same
// layers. `PipeMonadic` gives them those layers by applying `OrElseMonadic` as a transformer
// over `AndThenMonadic`.
// Source: the knowledge base's *Monad markers* and *The pipeline provider*.
#[test]
pub fn test_or_else_over_and_then_stops_on_outer_err_or_inner_ok() {
    let context = ErrorOnly::<&'static str>::default();
    let code = PhantomData::<()>;

    assert_eq!(
        PipeMonadic::<
            OrElseMonadicTrans<AndThenMonadic>,
            Product![ReturnOkErr, ReturnOkErr, ReturnOkErr],
        >::compute(&context, code, 1),
        Ok(Err(1)),
    );

    assert_eq!(
        PipeMonadic::<
            OrElseMonadicTrans<AndThenMonadic>,
            Product![ReturnOkErr, ReturnOkOk, ReturnOkErr],
        >::compute(&context, code, 1),
        Ok(Ok(())),
    );

    assert_eq!(
        PipeMonadic::<
            OrElseMonadicTrans<AndThenMonadic>,
            Product![ReturnErr, ReturnOkOk, ReturnOkErr],
        >::compute(&context, code, 1),
        Err("error"),
    );

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![ReturnOkErr, ReturnOkErr, ReturnOkErr]>::try_compute(
            &context, code, 1
        ),
        Ok(Err(1)),
    );

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![ReturnOkErr, ReturnOkOk, ReturnOkErr]>::try_compute(
            &context, code, 1
        ),
        Ok(Ok(())),
    );

    assert_eq!(
        PipeMonadic::<OrElseMonadic, Product![ReturnErr, ReturnOkOk, ReturnOkErr]>::try_compute(
            &context, code, 1
        ),
        Err("error"),
    );

    assert_eq!(
        block_on(PipeMonadic::<
            OrElseMonadic,
            Product![ReturnOkErr, ReturnOkErr, ReturnOkErr],
        >::handle(&context, code, 1)),
        Ok(Err(1)),
    );

    assert_eq!(
        block_on(PipeMonadic::<
            OrElseMonadic,
            Product![ReturnOkErr, ReturnOkOk, ReturnOkErr],
        >::handle(&context, code, 1)),
        Ok(Ok(())),
    );

    assert_eq!(
        block_on(PipeMonadic::<
            OrElseMonadic,
            Product![ReturnErr, ReturnOkOk, ReturnOkErr],
        >::handle(&context, code, 1)),
        Err("error"),
    );
}
