//! Trait objects as the input of the handler traits that `cgp-handler` marks with
//! `#[derive_dyn_dispatch]`: `CanComputeRef` and `CanTryComputeRef`.
//!
//! See cgp-knowledge-base/cgp/reference/components/handler.md.

use core::marker::PhantomData;

use cgp::core::component::{UseDispatch, UseDynDispatch};
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{
    CanComputeRef, CanTryComputeRef, ComputerRef, ComputerRefComponent, DynDispatchComputerRef,
    DynDispatchTryComputerRef, TryComputerRef, TryComputerRefComponent,
};
use cgp::prelude::*;

pub struct Show;

#[cgp_impl(new ShowNumber)]
impl ComputerRef<Show, u64> {
    type Output = String;

    fn compute_ref(&self, _code: PhantomData<Show>, input: &u64) -> String {
        format!("number {input}")
    }
}

#[cgp_impl(new ShowText)]
impl ComputerRef<Show, String> {
    type Output = String;

    fn compute_ref(&self, _code: PhantomData<Show>, input: &String) -> String {
        format!("text {input}")
    }
}

#[cgp_impl(new ParseText)]
#[use_type(HasErrorType.{Error = String})]
impl TryComputerRef<Show, String> {
    type Output = u64;

    fn try_compute_ref(&self, _code: PhantomData<Show>, input: &String) -> Result<u64, Error> {
        input.parse().map_err(|_| format!("no number: {input}"))
    }
}

pub type AnyShow = Box<dyn DynDispatchComputerRef<App, Show, Output = String>>;
pub type AnyParse = Box<dyn DynDispatchTryComputerRef<App, Show, Output = u64>>;

#[derive(CgpData)]
pub enum Input {
    Number(u64),
    Other(AnyShow),
}

pub struct App;

delegate_components! {
    App {
        open { ComputerRefComponent, TryComputerRefComponent };

        ErrorTypeProviderComponent: UseType<String>,

        @ComputerRefComponent.Show.u64: ShowNumber,
        @ComputerRefComponent.Show.String: ShowText,
        @ComputerRefComponent.Show.AnyShow: UseDynDispatch,
        @ComputerRefComponent.Show.Input: UseDispatch,

        @TryComputerRefComponent.Show.String: ParseText,
        @TryComputerRefComponent.Show.AnyParse: UseDynDispatch,
    }
}

check_components! {
    App {
        ComputerRefComponent: [(Show, AnyShow), (Show, Input)],
        TryComputerRefComponent: (Show, AnyParse),
    }
}

const SHOW: PhantomData<Show> = PhantomData;

// Property: for all inputs `i`, `App.compute_ref(SHOW, &p)` returns `App.compute_ref(SHOW, &i)`,
//   where `p` holds `i` as a trait object, also inside the variant of an enum.
// Inputs: two inputs with a provider each, and an enum whose variant holds a third.
#[test]
fn compute_ref_takes_a_trait_object() {
    let inputs: [AnyShow; 2] = [Box::new(1_u64), Box::new("a".to_owned())];

    let outputs = inputs.each_ref().map(|input| App.compute_ref(SHOW, input));
    assert_eq!(outputs, ["number 1", "text a"]);

    let input = Input::Other(Box::new("b".to_owned()));
    assert_eq!(App.compute_ref(SHOW, &input), "text b");
}

// Property: for all inputs `i`, `App.try_compute_ref(SHOW, &p)` returns
//   `App.try_compute_ref(SHOW, &i)`, its error included, where `p` holds `i` as a trait object.
// Inputs: one that succeeds, and one that gives the context's error.
#[test]
fn try_compute_ref_takes_a_trait_object() {
    let number: AnyParse = Box::new("12".to_owned());
    assert_eq!(App.try_compute_ref(SHOW, &number), Ok(12));

    let text: AnyParse = Box::new("a".to_owned());
    assert_eq!(
        App.try_compute_ref(SHOW, &text),
        Err("no number: a".to_owned())
    );
}
