//! One unit test per file. Each file is self-contained: it defines its own
//! `#[cgp_computer]` handlers and drives them through the monadic combinators
//! at module scope, so the wiring of one test never leaks into another.

// The `or_else` monad: `PipeMonadic<OrElseMonadic, ..>` and `OrElse` sequence
// handlers, passing each `Err` value to the next step and short-circuiting on the first `Ok`.
pub mod or_else_monadic;

// The `and_then` monad, the dual of the `or_else` monad: `PipeMonadic<AndThenMonadic, ..>`
// and `AndThen` pass each `Ok` value to the next step and short-circuit on the first `Err`.
pub mod and_then_monadic;

// The `or_else` transformer `OrElseMonadicTrans<Inner>` stacked over `AndThenMonadic`,
// plus running the same pipeline via `try_compute` and the async `handle`.
pub mod or_else_and_then_monadic_trans;

// Every stack of two monads, two stacks of three, and each marker with the fallible members,
// compared with a loop that matches on the nested `Result`.
pub mod stacked_monads;
