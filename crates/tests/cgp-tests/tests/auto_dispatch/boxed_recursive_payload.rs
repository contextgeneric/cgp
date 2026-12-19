//! An enum that holds itself through `Box`, whose boxed payload implements the trait by
//! calling it on the enum.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Expr {
    Literal(Literal),
    Negate(Box<Expr>),
}

pub struct Literal(pub i64);

#[cgp_auto_dispatch]
pub trait CanEvaluate {
    fn evaluate(&self) -> i64;
}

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

// Concern: an impl for `Box<Expr>` could conflict with the blanket impl, and proving
//   `Expr`'s walk bound could make the trait solver recurse, since the payload's impl
//   calls back into `Expr`.
// Handled: `Box` is a fundamental type, so `Box<Expr>` counts as local, and no other crate
//   can give it the blanket impl's `HasFields` bound; the payload's impl has no `where`
//   clause, so its body's call on `Expr` is checked apart from the walk's bound.
// Property: for all `e: Expr`, `Expr::Negate(Box::new(e)).evaluate() == -e.evaluate()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the nested value takes the `Negate` step twice before it reaches a `Literal`.
#[test]
fn an_enum_that_holds_itself_through_box_dispatches() {
    let nested = Expr::Negate(Box::new(Expr::Negate(Box::new(Expr::Literal(Literal(4))))));

    assert_eq!(Expr::Literal(Literal(4)).evaluate(), 4, "a literal");
    assert_eq!(
        Expr::Negate(Box::new(Expr::Literal(Literal(4)))).evaluate(),
        -4,
        "one negation"
    );
    assert_eq!(nested.evaluate(), 4, "two negations");
}
