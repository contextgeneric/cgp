use syn::{Attribute, Expr};

/// Replaces `expr` by `replacement`, which takes over the attributes of `expr`.
///
/// Precondition: `replacement` has no attributes of its own, and both are of a form that
/// `attributes_mut` lists.
/// Postcondition: `expr` is `replacement` under the attributes of the old `expr`, in their order
/// and with their spans.
pub fn replace_expr(expr: &mut Expr, mut replacement: Expr) {
    if let (Some(old), Some(new)) = (attributes_mut(expr), attributes_mut(&mut replacement)) {
        *new = core::mem::take(old);
    }
    *expr = replacement;
}

/// The attributes of an expression that a visitor replaces or writes; `syn` has no accessor that
/// serves every form.
fn attributes_mut(expr: &mut Expr) -> Option<&mut Vec<Attribute>> {
    match expr {
        Expr::Block(expr) => Some(&mut expr.attrs),
        Expr::Call(expr) => Some(&mut expr.attrs),
        Expr::Macro(expr) => Some(&mut expr.attrs),
        Expr::Match(expr) => Some(&mut expr.attrs),
        Expr::MethodCall(expr) => Some(&mut expr.attrs),
        Expr::Struct(expr) => Some(&mut expr.attrs),
        _ => None,
    }
}
