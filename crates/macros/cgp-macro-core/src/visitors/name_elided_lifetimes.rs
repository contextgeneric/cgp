use syn::visit_mut::{self, VisitMut};

/// Names each elided reference lifetime and each `'_`, except inside the arguments of an `Fn`-style
/// bound or a bare `fn` type, whose elided lifetimes those types bind themselves.
pub struct NameElidedLifetimes<'a> {
    /// The name that each elided lifetime takes.
    pub to: &'a syn::Lifetime,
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
