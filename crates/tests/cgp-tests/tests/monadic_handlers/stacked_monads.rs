//! Every stack of two monads, two stacks of three, and each marker with the fallible members,
//! compared with a loop that matches on the nested `Result`.
//!
//! See cgp-knowledge-base/cgp/concepts/monadic-handlers.md and
//! cgp-knowledge-base/cgp/reference/providers/monad_providers.md.

use core::fmt::Debug;

use cgp::core::error::ErrorOnly;
use cgp::extra::handler::{
    Computer, ComputerComponent, Handler, PromoteAsync, TryComputer, TryPromote,
};
use cgp::extra::monad::monadic::and_then::{AndThenMonadic, AndThenMonadicTrans};
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::extra::monad::monadic::or_else::{OrElseMonadic, OrElseMonadicTrans};
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;
use futures::executor::block_on;

const CODE: PhantomData<()> = PhantomData;

/// A nested `Result` whose every leaf is a `u8`, with a number for each leaf.
pub trait Nested: Debug + PartialEq {
    const LEAVES: u8;

    fn at_leaf(leaf: u8, value: u8) -> Self;
}

impl Nested for u8 {
    const LEAVES: u8 = 1;

    fn at_leaf(_leaf: u8, value: u8) -> Self {
        value
    }
}

// The leaves of `T` come first, and then those of `E`.
impl<T: Nested, E: Nested> Nested for Result<T, E> {
    const LEAVES: u8 = T::LEAVES + E::LEAVES;

    fn at_leaf(leaf: u8, value: u8) -> Self {
        match leaf.checked_sub(T::LEAVES) {
            None => Ok(T::at_leaf(leaf, value)),
            Some(leaf) => Err(E::at_leaf(leaf, value)),
        }
    }
}

const STEPS: u32 = 3;

/// The number of inputs that give each sequence of leaves once.
const fn inputs<T: Nested>() -> u8 {
    T::LEAVES.pow(STEPS)
}

/// The leaf that the step at `PLACE` returns: a digit of the input in the base `T::LEAVES`. Each
/// step adds `inputs`, which leaves the digits as they are and tells the steps' values apart.
fn step<T: Nested>(place: u32, value: u8) -> (u8, u8) {
    let leaf = value / T::LEAVES.pow(place) % T::LEAVES;

    (leaf, value + inputs::<T>())
}

pub struct Step<T, const PLACE: u32>(pub PhantomData<T>);

#[cgp_provider]
impl<Context, Code, T: Nested, const PLACE: u32> Computer<Context, Code, u8> for Step<T, PLACE> {
    type Output = T;

    fn compute(_context: &Context, _code: PhantomData<Code>, input: u8) -> T {
        let (leaf, value) = step::<T>(PLACE, input);

        T::at_leaf(leaf, value)
    }
}

/// What a pipeline of the steps gives when it goes on from the leaf `goes_on` alone.
fn expected<T: Nested>(goes_on: u8, mut value: u8) -> T {
    let mut leaf = goes_on;

    for place in 0..STEPS {
        if leaf == goes_on {
            (leaf, value) = step::<T>(place, value);
        }
    }

    T::at_leaf(leaf, value)
}

fn check<T: Nested>(goes_on: u8, run: impl Fn(u8) -> T) {
    for input in 0..inputs::<T>() {
        assert_eq!(run(input), expected::<T>(goes_on, input), "input {input}");
    }
}

type Steps<T> = Product![Step<T, 0>, Step<T, 1>, Step<T, 2>];

type InOk = Result<Result<u8, u8>, u8>;
type InErr = Result<u8, Result<u8, u8>>;
type InOkTwice = Result<InOk, u8>;

// Property: for all steps, a pipeline under a stack of two monads goes on from one leaf of the
//   nested `Result` and stops at the others. The base monad reads the outer `Result`, and the
//   transformer the one inside the half that the base goes on with.
#[test]
fn two_layers_go_on_from_one_leaf() {
    // The leaves of `InOk` are `Ok(Ok(_))`, `Ok(Err(_))`, and `Err(_)`.
    check::<InOk>(0, |input| {
        PipeMonadic::<AndThenMonadicTrans<AndThenMonadic>, Steps<InOk>>::compute(&(), CODE, input)
    });
    check::<InOk>(1, |input| {
        PipeMonadic::<OrElseMonadicTrans<AndThenMonadic>, Steps<InOk>>::compute(&(), CODE, input)
    });

    // The leaves of `InErr` are `Ok(_)`, `Err(Ok(_))`, and `Err(Err(_))`.
    check::<InErr>(1, |input| {
        PipeMonadic::<AndThenMonadicTrans<OrElseMonadic>, Steps<InErr>>::compute(&(), CODE, input)
    });
    check::<InErr>(2, |input| {
        PipeMonadic::<OrElseMonadicTrans<OrElseMonadic>, Steps<InErr>>::compute(&(), CODE, input)
    });
}

// Property: a third layer reads the `Result` inside the half that the second goes on with.
#[test]
fn three_layers_go_on_from_one_leaf() {
    // The leaves are `Ok(Ok(Ok(_)))`, `Ok(Ok(Err(_)))`, `Ok(Err(_))`, and `Err(_)`.
    type AllAndThen = AndThenMonadicTrans<AndThenMonadicTrans<AndThenMonadic>>;
    type OrElseInside = OrElseMonadicTrans<AndThenMonadicTrans<AndThenMonadic>>;

    check::<InOkTwice>(0, |input| {
        PipeMonadic::<AllAndThen, Steps<InOkTwice>>::compute(&(), CODE, input)
    });
    check::<InOkTwice>(1, |input| {
        PipeMonadic::<OrElseInside, Steps<InOkTwice>>::compute(&(), CODE, input)
    });
}

// Property: a pipeline under `IdentMonadic` runs every step on the whole output of the one before.
#[test]
fn ident_goes_on_with_everything() {
    check::<u8>(0, |input| {
        PipeMonadic::<IdentMonadic, Steps<u8>>::compute(&(), CODE, input)
    });
}

type TrySteps<T> = Product![
    TryPromote<Step<T, 0>>,
    TryPromote<Step<T, 1>>,
    TryPromote<Step<T, 2>>
];

type HandlerSteps<T> = Product![
    PromoteAsync<TryPromote<Step<T, 0>>>,
    PromoteAsync<TryPromote<Step<T, 1>>>,
    PromoteAsync<TryPromote<Step<T, 2>>>,
];

/// Compares both fallible members of a pipeline, whose outer `Result` holds the context's error.
macro_rules! check_fallible {
    ( $monad:ty, $output:ty, $goes_on:expr ) => {
        let context = ErrorOnly::<u8>::default();

        check::<$output>($goes_on, |input| {
            PipeMonadic::<$monad, TrySteps<$output>>::try_compute(&context, CODE, input)
        });
        check::<$output>($goes_on, |input| {
            block_on(PipeMonadic::<$monad, HandlerSteps<$output>>::handle(
                &context, CODE, input,
            ))
        });
    };
}

// Property: for `TryComputer` and `Handler`, an error of the context stops the pipeline under every
//   marker, and the marker reads the value inside the success.
#[test]
fn fallible_members_stop_at_the_error_of_the_context() {
    check_fallible!(IdentMonadic, Result<u8, u8>, 0);
    check_fallible!(AndThenMonadic, InOk, 0);
    check_fallible!(OrElseMonadic, InOk, 1);
    check_fallible!(AndThenMonadicTrans<AndThenMonadic>, InOkTwice, 0);
    check_fallible!(OrElseMonadicTrans<AndThenMonadic>, InOkTwice, 1);
}
