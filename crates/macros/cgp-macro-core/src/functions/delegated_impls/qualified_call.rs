use proc_macro2::TokenStream;
use quote::quote;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{
    Expr, FnArg, GenericParam, Generics, Ident, ImplItemFn, Pat, Path, Signature, Type, Visibility,
};

use crate::functions::parse_internal;

/// Builds an impl method with `signature` whose body calls the method `callee_method` on `callee`,
/// qualified by `trait_path`. The call passes `args`, and adds `.await` when the signature is
/// `async`.
///
/// Postcondition: the body is `<callee as trait_path>::callee_method::<T, N>(args)`, with the type
/// and const parameters in their order, so the call names one trait even when another trait in
/// scope has a method of that name, and it leaves no type or const to inference; each parameter
/// pattern loses its `mut`, which only a default body could use.
pub fn signature_to_qualified_call_impl_item_fn(
    signature: &Signature,
    callee: &Type,
    trait_path: &Path,
    callee_method: &Ident,
    args: &Punctuated<Expr, Comma>,
) -> syn::Result<ImplItemFn> {
    let await_expr: TokenStream = if signature.asyncness.is_some() {
        quote!( .await )
    } else {
        TokenStream::new()
    };

    let generic_args = method_generic_args(&signature.generics);

    let body = parse_internal!({
        < #callee as #trait_path > :: #callee_method #generic_args ( #args ) #await_expr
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

/// The turbofish that passes a method's own type and const parameters on, or nothing without any.
/// Lifetimes stay out, since Rust infers them, and refuses those that the call binds late.
fn method_generic_args(generics: &Generics) -> Option<TokenStream> {
    let args: Vec<&Ident> = generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Lifetime(_) => None,
            GenericParam::Type(param) => Some(&param.ident),
            GenericParam::Const(param) => Some(&param.ident),
        })
        .collect();

    (!args.is_empty()).then(|| quote!( ::<#(#args),*> ))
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
