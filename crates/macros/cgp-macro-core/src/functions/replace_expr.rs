use syn::{Attribute, Expr};

/// Replaces `expr` by `replacement`, which takes over the attributes of `expr`.
///
/// Precondition: `replacement` has no attributes of its own, and both are of a form that
/// `attributes_mut` lists.
/// Postcondition: `expr` is `replacement` under the attributes of the old `expr`, in their order
/// and with their spans.
pub fn replace_expr(expr: &mut Expr, mut replacement: Expr) {
    *attributes_mut(&mut replacement) = core::mem::take(attributes_mut(expr));
    *expr = replacement;
}

/// The attributes of an expression that a visitor replaces or writes; `syn` has no accessor that
/// serves every form.
///
/// A form that is missing here panics on each use, with or without an attribute, so a new visitor
/// cannot lose the attributes in silence.
fn attributes_mut(expr: &mut Expr) -> &mut Vec<Attribute> {
    match expr {
        Expr::Block(expr) => &mut expr.attrs,
        Expr::Call(expr) => &mut expr.attrs,
        Expr::Macro(expr) => &mut expr.attrs,
        Expr::Match(expr) => &mut expr.attrs,
        Expr::MethodCall(expr) => &mut expr.attrs,
        Expr::Struct(expr) => &mut expr.attrs,
        _ => unreachable!("no visitor replaces or writes another form of expression"),
    }
}
