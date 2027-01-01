//! Each step of promotion over a provider written by hand: `Promote`, `PromoteAsync`, `PromoteRef`,
//! and `TryPromote`, for every member of the handler family that the step serves.
//!
//! The providers here implement one member each, so a step that reached for another member of its
//! provider would fail to compile.
//!
//! See cgp-knowledge-base/cgp/reference/providers/handler_combinators.md.

use cgp::core::error::ErrorOnly;
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, AsyncComputerRef, AsyncComputerRefComponent, Computer,
    ComputerComponent, ComputerRef, ComputerRefComponent, Handler, HandlerComponent, HandlerRef,
    HandlerRefComponent, Producer, ProducerComponent, Promote, PromoteAsync, PromoteRef,
    TryComputer, TryComputerComponent, TryComputerRef, TryComputerRefComponent, TryPromote,
};
use cgp::prelude::*;
use futures::executor::block_on;

type App = ErrorOnly<&'static str>;

const CODE: PhantomData<()> = PhantomData;

fn half(value: u64) -> Result<u64, &'static str> {
    if value.is_multiple_of(2) {
        Ok(value / 2)
    } else {
        Err("odd")
    }
}

#[cgp_new_provider]
impl<Context, Code> Producer<Context, Code> for ProduceFive {
    type Output = u64;

    fn produce(_context: &Context, _code: PhantomData<Code>) -> u64 {
        5
    }
}

#[cgp_new_provider]
impl<Context, Code> Computer<Context, Code, u64> for Halve {
    type Output = Result<u64, &'static str>;

    fn compute(_context: &Context, _code: PhantomData<Code>, input: u64) -> Self::Output {
        half(input)
    }
}

#[cgp_new_provider]
impl<Code> TryComputer<App, Code, u64> for TryHalve {
    type Output = u64;

    fn try_compute(
        _context: &App,
        _code: PhantomData<Code>,
        input: u64,
    ) -> Result<u64, &'static str> {
        half(input)
    }
}

#[cgp_new_provider]
impl<Context, Code> AsyncComputer<Context, Code, u64> for HalveAsync {
    type Output = Result<u64, &'static str>;

    async fn compute_async(
        _context: &Context,
        _code: PhantomData<Code>,
        input: u64,
    ) -> Self::Output {
        half(input)
    }
}

#[cgp_new_provider]
impl<Code> Handler<App, Code, u64> for HandleHalve {
    type Output = u64;

    async fn handle(
        _context: &App,
        _code: PhantomData<Code>,
        input: u64,
    ) -> Result<u64, &'static str> {
        half(input)
    }
}

// Property: for all inputs `x`, `Promote` over a producer gives what the producer gives, and over
//   a computer it gives the computer's whole output inside `Ok`, a `Result` included.
#[test]
fn promote_adds_an_input_or_a_success() {
    let app = App::default();

    assert_eq!(Promote::<ProduceFive>::compute(&app, CODE, "unused"), 5);

    for input in [8, 7] {
        assert_eq!(
            Promote::<Halve>::try_compute(&app, CODE, input),
            Ok(half(input)),
        );
        assert_eq!(
            block_on(Promote::<HalveAsync>::handle(&app, CODE, input)),
            Ok(half(input)),
        );
    }
}

// Property: for all inputs `x`, `PromoteAsync` awaits to what the synchronous provider returns.
#[test]
fn promote_async_awaits_to_the_same_output() {
    let app = App::default();

    for input in [8, 7] {
        assert_eq!(
            block_on(PromoteAsync::<Halve>::compute_async(&app, CODE, input)),
            half(input),
        );
        assert_eq!(
            block_on(PromoteAsync::<TryHalve>::handle(&app, CODE, input)),
            half(input),
        );
    }
}

// Property: for all inputs `x`, `TryPromote` moves a `Result` between the output of an infallible
//   member and the failure of a fallible one, in both directions, and changes neither half.
#[test]
fn try_promote_moves_a_result_both_ways() {
    let app = App::default();

    for input in [8, 7] {
        assert_eq!(
            TryPromote::<Halve>::try_compute(&app, CODE, input),
            half(input),
        );
        assert_eq!(
            TryPromote::<TryHalve>::compute(&app, CODE, input),
            half(input),
        );
        assert_eq!(
            block_on(TryPromote::<HalveAsync>::handle(&app, CODE, input)),
            half(input),
        );
        assert_eq!(
            block_on(TryPromote::<HandleHalve>::compute_async(&app, CODE, input)),
            half(input),
        );
    }
}

/// Implements every member that takes an input for a borrowed `u64`.
pub struct HalveBorrowed;

#[cgp_provider]
impl<'a, Context, Code> Computer<Context, Code, &'a u64> for HalveBorrowed {
    type Output = Result<u64, &'static str>;

    fn compute(_context: &Context, _code: PhantomData<Code>, input: &'a u64) -> Self::Output {
        half(*input)
    }
}

#[cgp_provider]
impl<'a, Code> TryComputer<App, Code, &'a u64> for HalveBorrowed {
    type Output = u64;

    fn try_compute(
        _context: &App,
        _code: PhantomData<Code>,
        input: &'a u64,
    ) -> Result<u64, &'static str> {
        half(*input)
    }
}

#[cgp_provider]
impl<'a, Context, Code> AsyncComputer<Context, Code, &'a u64> for HalveBorrowed {
    type Output = Result<u64, &'static str>;

    async fn compute_async(
        _context: &Context,
        _code: PhantomData<Code>,
        input: &'a u64,
    ) -> Self::Output {
        half(*input)
    }
}

#[cgp_provider]
impl<'a, Code> Handler<App, Code, &'a u64> for HalveBorrowed {
    type Output = u64;

    async fn handle(
        _context: &App,
        _code: PhantomData<Code>,
        input: &'a u64,
    ) -> Result<u64, &'static str> {
        half(*input)
    }
}

// Property: for all inputs `x`, `PromoteRef` over a provider that takes `&x` gives, for each
//   borrowed member, what the provider gives.
#[test]
fn promote_ref_passes_the_borrow_as_the_input() {
    let app = App::default();

    for input in [8, 7] {
        assert_eq!(
            PromoteRef::<HalveBorrowed>::compute_ref(&app, CODE, &input),
            half(input),
        );
        assert_eq!(
            PromoteRef::<HalveBorrowed>::try_compute_ref(&app, CODE, &input),
            half(input),
        );
        assert_eq!(
            block_on(PromoteRef::<HalveBorrowed>::compute_async_ref(
                &app, CODE, &input
            )),
            half(input),
        );
        assert_eq!(
            block_on(PromoteRef::<HalveBorrowed>::handle_ref(&app, CODE, &input)),
            half(input),
        );
    }
}

/// Implements every borrowed member for a `u64`.
pub struct HalveRef;

#[cgp_provider]
impl<Context, Code> ComputerRef<Context, Code, u64> for HalveRef {
    type Output = Result<u64, &'static str>;

    fn compute_ref(_context: &Context, _code: PhantomData<Code>, input: &u64) -> Self::Output {
        half(*input)
    }
}

#[cgp_provider]
impl<Code> TryComputerRef<App, Code, u64> for HalveRef {
    type Output = u64;

    fn try_compute_ref(
        _context: &App,
        _code: PhantomData<Code>,
        input: &u64,
    ) -> Result<u64, &'static str> {
        half(*input)
    }
}

#[cgp_provider]
impl<Context, Code> AsyncComputerRef<Context, Code, u64> for HalveRef {
    type Output = Result<u64, &'static str>;

    async fn compute_async_ref(
        _context: &Context,
        _code: PhantomData<Code>,
        input: &u64,
    ) -> Self::Output {
        half(*input)
    }
}

#[cgp_provider]
impl<Code> HandlerRef<App, Code, u64> for HalveRef {
    type Output = u64;

    async fn handle_ref(
        _context: &App,
        _code: PhantomData<Code>,
        input: &u64,
    ) -> Result<u64, &'static str> {
        half(*input)
    }
}

// Property: for all inputs `x` that dereference to `y`, `PromoteRef` over a provider of a borrowed
//   member gives, for each owned member, what the provider gives for `&y`.
#[test]
fn promote_ref_dereferences_an_owned_input() {
    let app = App::default();

    for input in [8, 7] {
        assert_eq!(
            PromoteRef::<HalveRef>::compute(&app, CODE, Box::new(input)),
            half(input),
        );
        assert_eq!(
            PromoteRef::<HalveRef>::try_compute(&app, CODE, Box::new(input)),
            half(input),
        );
        assert_eq!(
            block_on(PromoteRef::<HalveRef>::compute_async(
                &app,
                CODE,
                Box::new(input)
            )),
            half(input),
        );
        assert_eq!(
            block_on(PromoteRef::<HalveRef>::handle(&app, CODE, Box::new(input))),
            half(input),
        );
    }
}
