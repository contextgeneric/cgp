use syn::visit::Visit;
use syn::visit_mut::{self, VisitMut};
use syn::{GenericParam, Signature};

use crate::types::dispatch::{DispatchForm, DispatchPosition};

/// The lifetime that a marked borrow names when the method does not declare it, such as a
/// trait's lifetime parameter or `'static`, or `None` for an owned form, an elided borrow, or a
/// method lifetime.
pub(super) fn fixed_lifetime(
    provider_sig: &Signature,
    form: &DispatchForm,
) -> Option<syn::Lifetime> {
    let (DispatchForm::Ref(Some(lifetime)) | DispatchForm::Mut(Some(lifetime))) = form else {
        return None;
    };

    let declared =
        provider_sig.generics.params.iter().any(
            |param| matches!(param, GenericParam::Lifetime(param) if &param.lifetime == lifetime),
        );

    (!declared).then(|| lifetime.clone())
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
pub(super) fn tie_walk_lifetime(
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
