//! Every entry of the promotion bundles, over a provider written by hand that implements one
//! member and has no wiring of its own.
//!
//! Each base with an input takes a `u64` and a `&u64`. The first serves the members that own their
//! input, and the second those that borrow it, since such an entry passes the borrow on as the
//! input. The steps themselves are tested in `promotion_steps.rs`.
//!
//! See cgp-knowledge-base/cgp/reference/providers/handler_combinators.md.

use core::borrow::Borrow;

use cgp::core::error::ErrorOnly;
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, AsyncComputerRef, Computer, ComputerComponent,
    ComputerRef, Handler, HandlerRef, Producer, ProducerComponent, PromoteAsyncComputer,
    PromoteComputer, PromoteHandler, PromoteProducer, PromoteTryComputer, PromoteTryProducer,
    TryComputer, TryComputerRef,
};
use cgp::prelude::*;
use futures::executor::block_on;

type App = ErrorOnly<&'static str>;

const CODE: PhantomData<()> = PhantomData;

/// The output of every base over an input: a failure for an odd number.
fn half(value: u64) -> Result<u64, &'static str> {
    if value.is_multiple_of(2) {
        Ok(value / 2)
    } else {
        Err("odd")
    }
}

#[cgp_new_provider]
impl<Context, Code, Input: Borrow<u64>> Computer<Context, Code, Input> for Halve {
    type Output = Result<u64, &'static str>;

    fn compute(_context: &Context, _code: PhantomData<Code>, input: Input) -> Self::Output {
        half(*input.borrow())
    }
}

#[cgp_new_provider]
impl<Context, Code, Input: Borrow<u64>> AsyncComputer<Context, Code, Input> for HalveAsync {
    type Output = Result<u64, &'static str>;

    async fn compute_async(
        _context: &Context,
        _code: PhantomData<Code>,
        input: Input,
    ) -> Self::Output {
        half(*input.borrow())
    }
}

#[cgp_new_provider]
impl<Context, Code> Producer<Context, Code> for ProduceFive {
    type Output = u64;

    fn produce(_context: &Context, _code: PhantomData<Code>) -> u64 {
        5
    }
}

pub struct ProduceHalf<const VALUE: u64>;

#[cgp_provider]
impl<Context, Code, const VALUE: u64> Producer<Context, Code> for ProduceHalf<VALUE> {
    type Output = Result<u64, &'static str>;

    fn produce(_context: &Context, _code: PhantomData<Code>) -> Self::Output {
        half(VALUE)
    }
}

// Property: for all inputs `x`, each entry of `PromoteComputer<P>` gives the output of `P` over `x`
//   in the shape of its member. A fallible member succeeds with it, also when it is an `Err`.
#[test]
fn promote_computer_succeeds_with_the_whole_output() {
    type Bundle = PromoteComputer<Halve>;

    let app = App::default();

    for input in [8, 7] {
        let output = half(input);

        assert_eq!(Bundle::compute_ref(&app, CODE, &input), output);
        assert_eq!(Bundle::try_compute(&app, CODE, input), Ok(output));
        assert_eq!(Bundle::try_compute_ref(&app, CODE, &input), Ok(output));
        assert_eq!(block_on(Bundle::compute_async(&app, CODE, input)), output);
        assert_eq!(
            block_on(Bundle::compute_async_ref(&app, CODE, &input)),
            output,
        );
        assert_eq!(block_on(Bundle::handle(&app, CODE, input)), Ok(output));
        assert_eq!(block_on(Bundle::handle_ref(&app, CODE, &input)), Ok(output));
    }
}

// Property: for all inputs `x`, each entry of `PromoteTryComputer<P>` gives the output of `P` over
//   `x`, whose `Err` is the failure of a fallible member and the output of the others.
#[test]
fn promote_try_computer_fails_where_the_output_is_an_error() {
    type Bundle = PromoteTryComputer<Halve>;

    let app = App::default();

    for input in [8, 7] {
        let output = half(input);

        assert_eq!(Bundle::compute_ref(&app, CODE, &input), output);
        assert_eq!(Bundle::try_compute(&app, CODE, input), output);
        assert_eq!(Bundle::try_compute_ref(&app, CODE, &input), output);
        assert_eq!(block_on(Bundle::compute_async(&app, CODE, input)), output);
        assert_eq!(
            block_on(Bundle::compute_async_ref(&app, CODE, &input)),
            output,
        );
        assert_eq!(block_on(Bundle::handle(&app, CODE, input)), output);
        assert_eq!(block_on(Bundle::handle_ref(&app, CODE, &input)), output);
    }
}

// Property: for all inputs, each entry of `PromoteProducer<P>` gives what `P` produces.
#[test]
fn promote_producer_ignores_the_input() {
    type Bundle = PromoteProducer<ProduceFive>;

    let app = App::default();
    let input = "unused";

    assert_eq!(Bundle::compute(&app, CODE, input), 5);
    assert_eq!(Bundle::compute_ref(&app, CODE, &input), 5);
    assert_eq!(Bundle::try_compute(&app, CODE, input), Ok(5));
    assert_eq!(Bundle::try_compute_ref(&app, CODE, &input), Ok(5));
    assert_eq!(block_on(Bundle::compute_async(&app, CODE, input)), 5);
    assert_eq!(block_on(Bundle::compute_async_ref(&app, CODE, &input)), 5);
    assert_eq!(block_on(Bundle::handle(&app, CODE, input)), Ok(5));
    assert_eq!(block_on(Bundle::handle_ref(&app, CODE, &input)), Ok(5));
}

// Property: for all inputs, each entry of `PromoteTryProducer<P>` gives what `P` produces, whose
//   `Err` is the failure of a fallible member and the output of the others.
#[test]
fn promote_try_producer_fails_where_the_output_is_an_error() {
    check_try_producer::<8>();
    check_try_producer::<7>();
}

fn check_try_producer<const VALUE: u64>() {
    let app = App::default();
    let input = "unused";
    let output = half(VALUE);

    macro_rules! bundle {
        ( $method:ident, $input:expr ) => {
            PromoteTryProducer::<ProduceHalf<VALUE>>::$method(&app, CODE, $input)
        };
    }

    assert_eq!(bundle!(compute, input), output);
    assert_eq!(bundle!(compute_ref, &input), output);
    assert_eq!(bundle!(try_compute, input), output);
    assert_eq!(bundle!(try_compute_ref, &input), output);
    assert_eq!(block_on(bundle!(compute_async, input)), output);
    assert_eq!(block_on(bundle!(compute_async_ref, &input)), output);
    assert_eq!(block_on(bundle!(handle, input)), output);
    assert_eq!(block_on(bundle!(handle_ref, &input)), output);
}

// Property: as for `PromoteComputer`, over an asynchronous base.
#[test]
fn promote_async_computer_succeeds_with_the_whole_output() {
    type Bundle = PromoteAsyncComputer<HalveAsync>;

    let app = App::default();

    for input in [8, 7] {
        let output = half(input);

        assert_eq!(
            block_on(Bundle::compute_async_ref(&app, CODE, &input)),
            output,
        );
        assert_eq!(block_on(Bundle::handle(&app, CODE, input)), Ok(output));
        assert_eq!(block_on(Bundle::handle_ref(&app, CODE, &input)), Ok(output));
    }
}

// Property: as for `PromoteTryComputer`, over an asynchronous base.
#[test]
fn promote_handler_fails_where_the_output_is_an_error() {
    type Bundle = PromoteHandler<HalveAsync>;

    let app = App::default();

    for input in [8, 7] {
        let output = half(input);

        assert_eq!(
            block_on(Bundle::compute_async_ref(&app, CODE, &input)),
            output,
        );
        assert_eq!(block_on(Bundle::handle(&app, CODE, input)), output);
        assert_eq!(block_on(Bundle::handle_ref(&app, CODE, &input)), output);
    }
}
