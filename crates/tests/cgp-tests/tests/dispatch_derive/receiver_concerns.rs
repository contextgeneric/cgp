//! The corner cases that receiver dispatch must handle: an enum with a lifetime parameter, and an
//! enum that holds itself through `Box`.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(LengthGetter)]
#[derive_dispatch]
pub trait HasLength {
    fn length(#[dispatch] &self) -> usize;
}

#[cgp_component(LengthTaker)]
#[derive_dispatch]
pub trait IntoLength {
    fn into_length(#[dispatch] self) -> usize;
}

#[derive(Debug, CgpData)]
pub enum Borrowed<'a> {
    Word(Word<'a>),
    Count(Count),
}

#[derive(Debug)]
pub struct Word<'a>(pub &'a str);
#[derive(Debug)]
pub struct Count(pub usize);

impl HasLength for Word<'_> {
    fn length(&self) -> usize {
        self.0.len()
    }
}

impl HasLength for Count {
    fn length(&self) -> usize {
        self.0
    }
}

impl IntoLength for Word<'_> {
    fn into_length(self) -> usize {
        self.0.len()
    }
}

impl IntoLength for Count {
    fn into_length(self) -> usize {
        self.0
    }
}

delegate_components! {
    <'a> Borrowed<'a> {
        [LengthGetterComponent, LengthTakerComponent]: UseDispatch,
    }
}

check_components! {
    Borrowed<'static> {
        LengthGetterComponent,
    }
}

// Concern: `UseDispatch`'s impl for a borrowed receiver bounds the walk `for<'__a__>` over
//   `ExtractorRef<'__a__>`, whose definition requires `Self: '__a__`, so an enum that borrows
//   could fail that bound.
// Handled: in part. rustc proves the `for<'__a__>` bound only for an enum that outlives every
//   lifetime, so a borrowing enum dispatches by `&self` or `&mut self` only as
//   `Borrowed<'static>`, as under `#[cgp_auto_dispatch]`, whose bound has the same form. An
//   outlives marker in the walk's parameters does not remove the limit. A receiver borrowed for a
//   trait lifetime parameter, `&'a self`, has no such bound, as `marked_lifetimes.rs` shows.
// Property: for all variants `V(p)` of `Borrowed<'static>`, `Borrowed::V(p).length()` equals
//   `p.length()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, so the walk takes its first and its last step.
#[test]
fn a_static_borrowing_enum_dispatches_by_ref() {
    assert_eq!(
        Borrowed::Word(Word("hello")).length(),
        Word("hello").length()
    );
    assert_eq!(Borrowed::Count(Count(3)).length(), 3);
}

// Concern: as above, for an owned receiver.
// Handled: an owned receiver takes `HasExtractor`, whose extractor has no lifetime, so its bound
//   has no `for<'__a__>`, and an enum that borrows a local value dispatches.
// Property: for all variants `V(p)` of `Borrowed<'a>`, `Borrowed::V(p).into_length()` equals
//   `p.into_length()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the text is a local `String`, so the enum's lifetime is shorter than `'static`.
#[test]
fn a_borrowing_enum_dispatches_by_value() {
    let text = String::from("hello");

    assert_eq!(
        Borrowed::Word(Word(&text)).into_length(),
        Word(&text).into_length()
    );
    assert_eq!(Borrowed::Count(Count(3)).into_length(), 3);
}

#[cgp_component(Evaluator)]
#[derive_dispatch]
pub trait CanEvaluate {
    fn evaluate(#[dispatch] &self) -> i64;
}

#[derive(Debug, CgpData)]
pub enum Expr {
    Literal(Literal),
    Negate(Box<Expr>),
}

#[derive(Debug)]
pub struct Literal(pub i64);

impl CanEvaluate for Literal {
    fn evaluate(&self) -> i64 {
        self.0
    }
}

// The boxed payload's own impl, which negates the expression it holds.
impl CanEvaluate for Box<Expr> {
    fn evaluate(&self) -> i64 {
        -(**self).evaluate()
    }
}

delegate_components! {
    Expr {
        EvaluatorComponent: UseDispatch,
    }
}

check_components! {
    Expr {
        EvaluatorComponent,
    }
}

// Concern: a payload `Box<Expr>` inside `Expr` could make the trait solver recurse while it proves
//   `UseDispatch`'s bound for `Expr`, since the payload's impl calls back into `Expr`.
// Handled: the payload's impl has no `where` clause; its body's call on `Expr` is checked once,
//   apart from `UseDispatch`'s bound, so the bound holds without a cycle.
// Property: for all `e: Expr`, `Expr::Negate(Box::new(e)).evaluate()` equals `-e.evaluate()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the nested value takes the `Negate` step twice before it reaches a `Literal`.
#[test]
fn an_enum_that_holds_itself_through_box_dispatches() {
    let nested = Expr::Negate(Box::new(Expr::Negate(Box::new(Expr::Literal(Literal(4))))));

    assert_eq!(Expr::Literal(Literal(4)).evaluate(), 4);
    assert_eq!(
        Expr::Negate(Box::new(Expr::Literal(Literal(4)))).evaluate(),
        -4
    );
    assert_eq!(nested.evaluate(), 4);
}
