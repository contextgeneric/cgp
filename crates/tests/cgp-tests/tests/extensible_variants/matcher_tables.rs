//! Each entry of the convenience matchers' tables resolves: a matcher that lists a handler
//! component serves it.
//!
//! See cgp-knowledge-base/cgp/reference/providers/dispatch_combinators.md.

use cgp::extra::dispatch::{
    MatchFirstWithFieldHandlers, MatchFirstWithFieldHandlersMut, MatchFirstWithFieldHandlersRef,
    MatchFirstWithValueHandlers, MatchFirstWithValueHandlersMut, MatchFirstWithValueHandlersRef,
    MatchWithFieldHandlers, MatchWithFieldHandlersRef, MatchWithValueHandlers,
    MatchWithValueHandlersMut, MatchWithValueHandlersRef,
};
use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, AsyncComputerRef, AsyncComputerRefComponent, Computer,
    ComputerComponent, ComputerRef, ComputerRefComponent, PromoteRef,
};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

pub struct Circle;

pub struct Square;

/// Accepts every input, so that a check depends on the matcher alone.
pub struct AcceptAny;

#[cgp_provider]
impl<Context, Code, Input> Computer<Context, Code, Input> for AcceptAny {
    type Output = ();

    fn compute(_context: &Context, _code: PhantomData<Code>, _input: Input) {}
}

#[cgp_provider]
impl<Context, Code, Input> AsyncComputer<Context, Code, Input> for AcceptAny {
    type Output = ();

    async fn compute_async(_context: &Context, _code: PhantomData<Code>, _input: Input) {}
}

#[cgp_provider]
impl<Context, Code, Input> ComputerRef<Context, Code, Input> for AcceptAny {
    type Output = ();

    fn compute_ref(_context: &Context, _code: PhantomData<Code>, _input: &Input) {}
}

#[cgp_provider]
impl<Context, Code, Input> AsyncComputerRef<Context, Code, Input> for AcceptAny {
    type Output = ();

    async fn compute_async_ref(_context: &Context, _code: PhantomData<Code>, _input: &Input) {}
}

pub struct App;

// Property: each matcher serves `Computer` and `AsyncComputer` over the form of input that its
//   name gives.
check_components! {
    #[check_trait(CheckOwned)]
    #[check_providers(MatchWithFieldHandlers<AcceptAny>, MatchWithValueHandlers<AcceptAny>)]
    App {
        [ComputerComponent, AsyncComputerComponent]: ((), Shape),
    }
}

check_components! {
    #[check_trait(CheckBorrowed)]
    #[check_providers(MatchWithFieldHandlersRef<AcceptAny>, MatchWithValueHandlersRef<AcceptAny>)]
    <'a> App {
        [ComputerComponent, AsyncComputerComponent]: ((), &'a Shape),
    }
}

check_components! {
    #[check_trait(CheckMutablyBorrowed)]
    #[check_providers(MatchWithValueHandlersMut<AcceptAny>)]
    <'a> App {
        [ComputerComponent, AsyncComputerComponent]: ((), &'a mut Shape),
    }
}

check_components! {
    #[check_trait(CheckFirstOwned)]
    #[check_providers(
        MatchFirstWithFieldHandlers<AcceptAny>,
        MatchFirstWithValueHandlers<AcceptAny>,
    )]
    App {
        [ComputerComponent, AsyncComputerComponent]: ((), (Shape, u32)),
    }
}

check_components! {
    #[check_trait(CheckFirstBorrowed)]
    #[check_providers(
        MatchFirstWithFieldHandlersRef<AcceptAny>,
        MatchFirstWithValueHandlersRef<AcceptAny>,
    )]
    <'a> App {
        [ComputerComponent, AsyncComputerComponent]: ((), (&'a Shape, u32)),
    }
}

check_components! {
    #[check_trait(CheckFirstMutablyBorrowed)]
    #[check_providers(
        MatchFirstWithFieldHandlersMut<AcceptAny>,
        MatchFirstWithValueHandlersMut<AcceptAny>,
    )]
    <'a> App {
        [ComputerComponent, AsyncComputerComponent]: ((), (&'a mut Shape, u32)),
    }
}

// Property: the borrowed value matcher also serves the two components that take a reference, and
//   `PromoteRef` gives them to the borrowed field matcher.
check_components! {
    #[check_trait(CheckByReference)]
    #[check_providers(
        MatchWithValueHandlersRef<AcceptAny>,
        PromoteRef<MatchWithFieldHandlersRef<AcceptAny>>,
    )]
    App {
        [ComputerRefComponent, AsyncComputerRefComponent]: ((), Shape),
    }
}
