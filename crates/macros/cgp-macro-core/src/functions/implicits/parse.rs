use std::mem;

use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit::{self, Visit};
use syn::{Attribute, FnArg, Meta, Pat, PatIdent, PatType, Receiver};

use crate::functions::parse_field_type_with;
use crate::types::implicits::{ImplicitArgField, ImplicitArgFields, implicit_read};

/// Extracts the `#[implicit]` arguments and parses them into fields.
pub fn extract_and_parse_implicit_args(
    args: &mut Punctuated<FnArg, Comma>,
) -> syn::Result<ImplicitArgFields> {
    let implicit_fn_args = extract_implicit_args(args)?;

    if implicit_fn_args.is_empty() {
        return Ok(ImplicitArgFields::default());
    }

    let Some(FnArg::Receiver(receiver)) = args.first() else {
        return Err(syn::Error::new_spanned(
            &args,
            "The first argument of a function with implicit arguments must be `self`",
        ));
    };

    let mut implicit_args = Vec::new();

    for arg in implicit_fn_args {
        let spec = parse_implicit_arg(receiver, &arg)?;
        implicit_args.push(spec);
    }

    // A `&mut` implicit reads through `get_field_mut`, which borrows the whole
    // context exclusively for the rest of the body, so it cannot coexist with any
    // other implicit read — the emitted impl would borrow the context mutably and
    // (im)mutably at once and fail to compile. Purely immutable implicits are all
    // shared borrows and combine freely, so the constraint applies only once a
    // mutable one is present.
    let has_mutable = implicit_args.iter().any(|field| field.field_mut.is_some());

    if has_mutable && implicit_args.len() > 1 {
        return Err(syn::Error::new_spanned(
            &args,
            "a `&mut` implicit argument must be the only implicit argument, since its mutable borrow of the context conflicts with reading any other field",
        ));
    }

    Ok(ImplicitArgFields::new(implicit_args))
}

/// Parses one `#[implicit]` argument into a field.
pub fn parse_implicit_arg(receiver: &Receiver, arg: &PatType) -> syn::Result<ImplicitArgField> {
    let Pat::Ident(pat_ident) = &*arg.pat else {
        return Err(syn::Error::new_spanned(&arg.pat, "Expected an identifier"));
    };

    if has_mut_pattern(&arg.pat) {
        return Err(syn::Error::new_spanned(
            &arg.pat,
            "Mutable variables are not allowed in implicit arguments. (Explicitly clone a `&` reference if you want a mutable local copy of the value)",
        ));
    }

    let arg_type = arg.ty.as_ref().clone();

    // `parse_field_type` derives the field-access mutability from the reference in
    // the argument type — the outer `&mut` of a `&mut T`/`&mut [T]`, or the inner
    // `&mut` of an `Option<&mut T>` — and rejects a mutable read without a `&mut
    // self` receiver. The receiver's own mutability never forces a mutable read of
    // an immutably-typed argument.
    let (field_type, field_mode, field_mut) =
        parse_field_type_with(&arg_type, &receiver.mutability, true)?;
    let read = implicit_read(&field_mode, field_mut);

    let spec = ImplicitArgField {
        field_name: pat_ident.ident.clone(),
        field_type,
        field_mut,
        field_mode,
        read,
        arg_type,
    };

    Ok(spec)
}

/// Removes the `#[implicit]` arguments from a signature and returns them.
pub fn extract_implicit_args(args: &mut Punctuated<FnArg, Comma>) -> syn::Result<Vec<PatType>> {
    let mut implicit_args = Vec::new();

    let process_args = mem::take(args);

    for arg in process_args.into_iter() {
        if let FnArg::Typed(mut arg) = arg {
            if is_implicit_arg(&mut arg)? {
                implicit_args.push(arg);
            } else {
                args.push(FnArg::Typed(arg));
            }
        } else {
            args.push(arg);
        }
    }

    Ok(implicit_args)
}

/// Returns whether an argument carries `#[implicit]`, rejecting a malformed form.
pub fn is_implicit_arg(arg: &mut PatType) -> syn::Result<bool> {
    let mut res = false;

    let attrs = mem::take(&mut arg.attrs);

    for attr in attrs {
        if is_implicit_attr(&attr) {
            res = true;
        } else if attr.path().is_ident("implicit") {
            // `#[implicit]` is a bare marker; a list or name-value form such as
            // `#[implicit(...)]` or `#[implicit = ...]` is a mistake. Reject it here
            // rather than leaving the stray attribute on the parameter, where it
            // would surface far downstream as an obscure "cannot find attribute
            // `implicit`" error.
            return Err(syn::Error::new_spanned(
                &attr,
                "`#[implicit]` does not take any arguments; write it as a bare `#[implicit]`",
            ));
        } else {
            arg.attrs.push(attr);
        }
    }

    Ok(res)
}

/// Returns whether an attribute is the bare `#[implicit]` marker.
pub fn is_implicit_attr(attr: &Attribute) -> bool {
    match &attr.meta {
        Meta::Path(path) => path.is_ident("implicit"),
        _ => false,
    }
}

/// Returns whether a pattern binds a mutable variable.
pub fn has_mut_pattern(pat: &Pat) -> bool {
    let mut checker = MutChecker { has_mut: false };
    checker.visit_pat(pat);
    checker.has_mut
}

struct MutChecker {
    has_mut: bool,
}

impl<'ast> Visit<'ast> for MutChecker {
    fn visit_pat_ident(&mut self, node: &'ast PatIdent) {
        if node.mutability.is_some() {
            self.has_mut = true;
        }
        // Continue walking through the rest of the pattern
        visit::visit_pat_ident(self, node);
    }
}
