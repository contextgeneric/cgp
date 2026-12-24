use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Expr, FnArg, ImplItemFn, Pat, Path, Signature, Type, Visibility};

use crate::functions::parse_internal;

/// Builds an impl method with `signature` whose body calls the same-named method on `callee`,
/// qualified by `trait_path`. The call passes `args`, and adds `.await` when the signature is
/// `async`.
///
/// Postcondition: the body is `<callee as trait_path>::name(args)`, so the call names one trait
/// even when another trait in scope has a method of that name; each parameter pattern loses its
/// `mut`, which only a default body could use.
pub fn signature_to_qualified_call_impl_item_fn(
    signature: &Signature,
    callee: &Type,
    trait_path: &Path,
    args: &Punctuated<Expr, Comma>,
) -> syn::Result<ImplItemFn> {
    let fn_name = &signature.ident;

    let await_expr: TokenStream = if signature.asyncness.is_some() {
        quote!( .await )
    } else {
        TokenStream::new()
    };

    let body = parse_internal!({
        < #callee as #trait_path > :: #fn_name ( #args ) #await_expr
    });

    let mut sig = signature.clone();
    strip_parameter_mutability(&mut sig);

    Ok(ImplItemFn {
        attrs: Vec::new(),
        vis: Visibility::Inherited,
        defaultness: None,
        sig,
        block: body,
    })
}

/// Removes `mut` from each named parameter of `signature`, which a declaration without a body or
/// a forwarding body has no use for. A `&mut self` receiver keeps its `mut`, which belongs to its
/// type.
pub fn strip_parameter_mutability(signature: &mut Signature) {
    for input in signature.inputs.iter_mut() {
        match input {
            FnArg::Typed(arg) => {
                if let Pat::Ident(pat) = arg.pat.as_mut() {
                    pat.mutability = None;
                }
            }
            FnArg::Receiver(receiver) => {
                if receiver.reference.is_none() {
                    receiver.mutability = None;
                }
            }
        }
    }
}
