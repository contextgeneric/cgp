use syn::visit::Visit;
use syn::visit_mut::{self, VisitMut};
use syn::{GenericParam, Lifetime, Signature};

use super::future::future_output;
use crate::types::dispatch::{DispatchForm, DispatchPosition};

/// How a method's walk takes the lifetime of the value it dispatches on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WalkLifetime {
    /// The method takes the value by value, so the walk borrows nothing.
    Owned,
    /// The method borrows the value for a lifetime that it does not declare, such as a trait's
    /// `'a` in `&'a self` or `'static`, which the walk keeps as it is.
    Fixed(Lifetime),
    /// The method borrows the value for an elided lifetime or one of its own, which the walk names
    /// `'__a__` and takes as a parameter, so the impl that starts the walk quantifies it.
    Quantified,
    /// As `Quantified`, for an asynchronous method whose walk names `'__a__` only in the marked
    /// input. The walk then takes no lifetime parameter and reads the payload through `Borrow` or
    /// `BorrowMut`, since rustc proves the dispatched future `Send` for a borrowed input only
    /// without the parameter (rust-lang/rust#100013).
    QuantifiedLifetimeFree,
}

impl WalkLifetime {
    /// The lifetime of the marked borrow in the walk: the fixed one, `'__a__` for a quantified
    /// walk, or `None` for an owned form.
    pub fn borrow_lifetime(&self) -> Option<Lifetime> {
        match self {
            WalkLifetime::Owned => None,
            WalkLifetime::Fixed(lifetime) => Some(lifetime.clone()),
            WalkLifetime::Quantified | WalkLifetime::QuantifiedLifetimeFree => {
                Some(syn::parse_quote!('__a__))
            }
        }
    }

    /// Whether the walk quantifies its own `'__a__`, with or without the parameter.
    pub fn is_quantified(&self) -> bool {
        matches!(
            self,
            WalkLifetime::Quantified | WalkLifetime::QuantifiedLifetimeFree
        )
    }

    /// Whether the walk trait takes `'__a__` as a parameter.
    pub fn has_parameter(&self) -> bool {
        matches!(self, WalkLifetime::Quantified)
    }
}

/// The walk's lifetime case for a method whose input at `marked_index` is the marked value,
/// taken in `form`, at `position`.
///
/// Precondition: `marked_index` indexes the marked input in `signature.inputs`, and `form` is
/// that input's form.
///
/// Postcondition: `Owned` exactly when `form` is `Owned`; `Fixed(l)` exactly when the marked
/// input borrows for `l` and `signature` does not declare `l`; otherwise
/// `QuantifiedLifetimeFree` exactly when the method is an `async fn` or returns
/// `impl Future<Output = …>`, and the signature that [`tie_walk_lifetime`] ties to `'__a__`
/// names `'__a__` nowhere outside the marked input; and `Quantified` in every other case.
pub fn classify_walk_lifetime(
    signature: &Signature,
    form: &DispatchForm,
    position: &DispatchPosition,
    marked_index: usize,
) -> WalkLifetime {
    let named = match form {
        DispatchForm::Owned => return WalkLifetime::Owned,
        DispatchForm::Ref(lifetime) | DispatchForm::Mut(lifetime) => lifetime.as_ref(),
    };

    let method_lifetime = match named {
        Some(lifetime) if declares_lifetime(signature, lifetime) => Some(lifetime),
        Some(lifetime) => return WalkLifetime::Fixed(lifetime.clone()),
        None => None,
    };

    let walk_lifetime: Lifetime = syn::parse_quote!('__a__);
    let mut tied = signature.clone();
    tie_walk_lifetime(&mut tied, method_lifetime, form, position, &walk_lifetime);

    if future_output(&tied).is_some()
        && !names_lifetime_outside(&tied, marked_index, &walk_lifetime)
    {
        WalkLifetime::QuantifiedLifetimeFree
    } else {
        WalkLifetime::Quantified
    }
}

/// Whether `signature`'s own generics declare `lifetime`.
fn declares_lifetime(signature: &Signature, lifetime: &Lifetime) -> bool {
    signature
        .generics
        .params
        .iter()
        .any(|param| matches!(param, GenericParam::Lifetime(param) if &param.lifetime == lifetime))
}

/// Whether `lifetime` appears in `signature` outside its input at `marked_index`: in its generics,
/// another input, or its output.
///
/// Postcondition: `false` exactly when every occurrence of `lifetime` is inside the marked input,
/// so a walk that replaces that input with its extractor no longer names `lifetime`.
pub(super) fn names_lifetime_outside(
    signature: &Signature,
    marked_index: usize,
    lifetime: &syn::Lifetime,
) -> bool {
    let mut finder = FindLifetime {
        lifetime,
        found: false,
    };

    finder.visit_generics(&signature.generics);

    for (index, input) in signature.inputs.iter().enumerate() {
        if index != marked_index {
            finder.visit_fn_arg(input);
        }
    }

    finder.visit_return_type(&signature.output);
    finder.found
}

pub(super) struct FindLifetime<'a> {
    pub(super) lifetime: &'a syn::Lifetime,
    pub(super) found: bool,
}

impl<'ast> Visit<'ast> for FindLifetime<'_> {
    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        if lifetime == self.lifetime {
            self.found = true;
        }
    }
}

/// Makes `walk_lifetime` the lifetime of the marked borrow in the walk's signature.
///
/// Precondition: `method_lifetime` is the method's own lifetime parameter that the marked borrow
/// names, as `'a` in `fn f<'a>(&'a self)`, or `None`.
///
/// Postcondition: `method_lifetime`, when given, is removed from the signature's generics and
/// replaced by `walk_lifetime` throughout; and under a borrowed receiver, named or not, each
/// elided lifetime in the output, which the receiver's elision gives the receiver's lifetime,
/// becomes `walk_lifetime`. Other signatures are unchanged.
pub fn tie_walk_lifetime(
    signature: &mut Signature,
    method_lifetime: Option<&syn::Lifetime>,
    form: &DispatchForm,
    position: &DispatchPosition,
    walk_lifetime: &syn::Lifetime,
) {
    if !form.is_borrowed() {
        return;
    }

    if let Some(lifetime) = method_lifetime {
        signature.generics.params = signature
            .generics
            .params
            .iter()
            .filter(|param| {
                !matches!(param, GenericParam::Lifetime(param) if &param.lifetime == lifetime)
            })
            .cloned()
            .collect();

        RenameLifetime {
            from: lifetime,
            to: walk_lifetime,
        }
        .visit_signature_mut(signature);
    }

    if *position == DispatchPosition::Receiver {
        NameElidedLifetimes { to: walk_lifetime }.visit_return_type_mut(&mut signature.output);
    }
}

/// Replaces one lifetime with another.
pub(super) struct RenameLifetime<'a> {
    pub(super) from: &'a syn::Lifetime,
    pub(super) to: &'a syn::Lifetime,
}

impl VisitMut for RenameLifetime<'_> {
    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        if lifetime == self.from {
            *lifetime = self.to.clone();
        }
    }
}

/// Names each elided reference lifetime and each `'_`, except inside the arguments of an `Fn`-style
/// bound or a bare `fn` type, whose elided lifetimes those types bind themselves.
pub(super) struct NameElidedLifetimes<'a> {
    pub(super) to: &'a syn::Lifetime,
}

impl VisitMut for NameElidedLifetimes<'_> {
    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
        if reference.lifetime.is_none() {
            reference.lifetime = Some(self.to.clone());
        }

        visit_mut::visit_type_reference_mut(self, reference);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut syn::Lifetime) {
        if lifetime.ident == "_" {
            *lifetime = self.to.clone();
        }
    }

    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _arguments: &mut syn::ParenthesizedGenericArguments,
    ) {
    }

    fn visit_type_bare_fn_mut(&mut self, _bare_fn: &mut syn::TypeBareFn) {}
}
