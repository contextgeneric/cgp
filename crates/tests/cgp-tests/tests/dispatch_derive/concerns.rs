//! The corner cases that the walk's runtime and its generated bounds must handle under argument
//! dispatch.
//!
//! A default body that binds a parameter with a pattern or `_` needs no test here:
//! `#[cgp_component]` rejects such a parameter before `#[derive_dispatch]`'s walk is generated, so
//! no consumer trait can reach the walk with one.

use cgp::core::component::UseDispatch;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

#[cgp_component(Namer)]
#[derive_dispatch]
pub trait CanName<T> {
    fn name(&self, #[dispatch] value: &T) -> String;

    // A default body, which `UseDispatch` replaces with its own dispatching method.
    fn shout(&self, #[dispatch] _value: &T) -> String {
        "default".to_owned()
    }
}

#[derive(Debug, CgpData)]
pub enum Twins {
    First(Payload),
    Second(Payload),
}

#[derive(Debug, CgpData)]
pub enum Signal {
    Off,
    On,
    Level(Payload),
}

#[derive(Debug)]
pub struct Payload(pub u8);

#[cgp_impl(new NamePayload)]
impl Namer<Payload> {
    fn name(&self, value: &Payload) -> String {
        format!("payload {}", value.0)
    }

    fn shout(&self, value: &Payload) -> String {
        format!("PAYLOAD {}!", value.0)
    }
}

#[cgp_impl(new NameNothing)]
impl Namer<Nil> {
    fn name(&self, _value: &Nil) -> String {
        "nothing".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        open NamerComponent;

        @NamerComponent.Payload: NamePayload,
        @NamerComponent.Nil: NameNothing,
        @NamerComponent.{Twins, Signal}: UseDispatch,
    }
}

check_components! {
    App {
        NamerComponent: [Twins, Signal],
    }
}

// Concern: two variants with one payload type both reach that type's provider, so a walk keyed by
//   the payload type would stop at the first variant whatever the value holds.
// Handled: each step's `ExtractField` is keyed by the variant's tag, so the walk stops at the
//   variant the value holds.
// Property: for both variants `V(p)` of `Twins`, `App.name(&Twins::V(p))` equals `App.name(&p)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn two_variants_with_one_payload_type() {
    assert_eq!(App.name(&Twins::First(Payload(1))), App.name(&Payload(1)));
    assert_eq!(App.name(&Twins::Second(Payload(2))), "payload 2");
}

// Concern: a fieldless variant's payload is `Nil`, so the walk needs a provider for `Nil`.
// Handled: the wiring is per payload type, as for any variant, so `@NamerComponent.Nil` serves
//   every fieldless variant of every enum, without the variant's name.
// Property: for each fieldless variant `V` of `Signal`, `App.name(&Signal::V)` equals
//   `App.name(&Nil)`, and the variant with a payload reaches its payload's provider.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn fieldless_variants_reach_the_nil_provider() {
    assert_eq!(App.name(&Signal::Off), App.name(&Nil));
    assert_eq!(App.name(&Signal::On), "nothing");
    assert_eq!(App.name(&Signal::Level(Payload(3))), "payload 3");
}

// Concern: a method with a default body could keep that body under `UseDispatch`, so the call
//   would run the default on the enum instead of the payload's provider.
// Handled: `UseDispatch`'s impl defines every method of the provider trait, the defaulted ones
//   included, by calling the method's walk.
// Property: for all variants `V(p)`, `App.shout(&Twins::V(p))` equals `App.shout(&p)`, which
//   `NamePayload` overrides, not the default body's `"default"`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
#[test]
fn a_method_with_a_default_body_dispatches() {
    assert_eq!(App.shout(&Twins::First(Payload(1))), App.shout(&Payload(1)));
    assert_eq!(App.shout(&Twins::Second(Payload(2))), "PAYLOAD 2!");
}

#[cgp_component(Evaluator)]
#[derive_dispatch]
pub trait CanEvaluate<T> {
    fn evaluate(&self, #[dispatch] value: &T) -> i64;
}

#[derive(Debug, CgpData)]
pub enum Expr {
    Literal(Literal),
    Negate(Box<Expr>),
}

#[derive(Debug)]
pub struct Literal(pub i64);

#[cgp_impl(new EvaluateLiteral)]
impl Evaluator<Literal> {
    fn evaluate(&self, value: &Literal) -> i64 {
        value.0
    }
}

pub struct Calculator;

// The boxed payload's provider, written for the one context, so its call back into `Expr` is
// checked in its body rather than in a `where` clause.
#[cgp_impl(new EvaluateNegate)]
impl Evaluator<Box<Expr>> for Calculator {
    fn evaluate(&self, value: &Box<Expr>) -> i64 {
        -self.evaluate(&**value)
    }
}

delegate_components! {
    Calculator {
        open EvaluatorComponent;

        @EvaluatorComponent.Literal: EvaluateLiteral,
        @EvaluatorComponent.Box<Expr>: EvaluateNegate,
        @EvaluatorComponent.Expr: UseDispatch,
    }
}

check_components! {
    Calculator {
        EvaluatorComponent: Expr,
    }
}

// Concern: a payload `Box<Expr>` whose provider evaluates the `Expr` inside could make the trait
//   solver recurse while it proves `UseDispatch`'s bound for `Expr`.
// Handled: in part. A provider written for the concrete context, as here, calls back into `Expr`
//   from its body, so the bound holds. A provider generic over the context that names
//   `CanEvaluate<Expr>` in `#[uses]` makes the bound depend on itself, and rustc reports `E0275`,
//   an overflow evaluating `UseDispatch: Evaluator<Context, Expr>`.
// Property: for all `e: Expr`, `Calculator.evaluate(&Expr::Negate(Box::new(e)))` equals
//   `-Calculator.evaluate(&e)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the nested value takes the `Negate` step twice before it reaches a `Literal`.
#[test]
fn an_enum_that_holds_itself_through_box_dispatches_on_an_argument() {
    let literal = Expr::Literal(Literal(4));
    let nested = Expr::Negate(Box::new(Expr::Negate(Box::new(Expr::Literal(Literal(4))))));

    assert_eq!(
        Calculator.evaluate(&Expr::Negate(Box::new(Expr::Literal(Literal(4))))),
        -Calculator.evaluate(&literal)
    );
    assert_eq!(Calculator.evaluate(&nested), 4);
}
