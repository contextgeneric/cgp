use proc_macro2::Span;
use syn::{Error, Expr, FnArg, Ident, ImplItemFn, Pat, Path, Signature, Type};

use crate::functions::{parse_internal, signature_to_qualified_call_impl_item_fn};

/// Build an impl method that keeps `signature` and forwards its arguments to the
/// same method of `call_trait` on `delegate_type`, as
/// [`signature_to_qualified_call_impl_item_fn`] builds the call.
pub fn signature_to_delegated_impl_item_fn(
    signature: &Signature,
    delegate_type: &Type,
    call_trait: &Path,
) -> syn::Result<ImplItemFn> {
    let args = signature
        .inputs
        .iter()
        .map(arg_to_expr)
        .collect::<syn::Result<_>>()?;

    signature_to_qualified_call_impl_item_fn(
        signature,
        delegate_type,
        call_trait,
        &signature.ident,
        &args,
    )
}

/// The expression that forwards an argument, which is the name from [`arg_to_ident`].
pub fn arg_to_expr(arg: &FnArg) -> syn::Result<Expr> {
    let ident = arg_to_ident(arg)?;
    Ok(parse_internal!(#ident))
}

/// The name an argument is forwarded by, a `mut value` parameter's included. A parameter without a
/// name of its own (`_`, `ref value`, a destructuring pattern) has none, so it is rejected with a
/// message saying what to write.
pub fn arg_to_ident(arg: &FnArg) -> syn::Result<Ident> {
    match arg {
        FnArg::Receiver(_) => Ok(Ident::new("self", Span::call_site())),
        FnArg::Typed(arg) => match arg.pat.as_ref() {
            Pat::Ident(pat) if pat.by_ref.is_none() && pat.subpat.is_none() => {
                Ok(pat.ident.clone())
            }
            pat => Err(Error::new_spanned(
                pat,
                "a component method parameter needs a plain name, since the generated impls forward each argument by name; write a name such as `_value`, and destructure inside a default body",
            )),
        },
    }
}
