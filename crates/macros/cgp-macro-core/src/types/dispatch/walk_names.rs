use quote::format_ident;
use syn::{GenericParam, Generics, Ident};

/// The parameters that the walk's items declare for themselves, whatever the trait.
const FIXED_PARAMS: [&str; 5] = [
    "__Extractor__",
    "__Tag__",
    "__Value__",
    "__Rest__",
    "__Inner__",
];

/// Names the parameters that a walk takes for the types it reads from its trait, the trait's own
/// associated types and those that it imports.
///
/// Invariant: `taken` holds every type and const parameter that the walk's items and the impl
/// that starts the walk declare so far, apart from those in `FIXED_PARAMS`.
#[derive(Clone, Debug)]
pub struct WalkNames {
    taken: Vec<Ident>,
}

impl WalkNames {
    /// The names for a trait with the generics `generics` that dispatches on `param`.
    pub fn new(generics: &Generics, param: &Ident) -> Self {
        let mut taken = vec![param.clone()];

        taken.extend(generics.params.iter().filter_map(|param| match param {
            GenericParam::Type(param) => Some(param.ident.clone()),
            GenericParam::Const(param) => Some(param.ident.clone()),
            GenericParam::Lifetime(_) => None,
        }));

        Self { taken }
    }

    /// The parameter for the associated type `assoc_ident`, which no later call returns again.
    ///
    /// Postcondition: `__X__` for `X`, or `__Xn__` with the least `n` from 1, so that the result
    /// is no fixed parameter of the walk, no parameter of the trait, not the dispatched parameter,
    /// and no earlier result.
    pub fn type_param(&mut self, assoc_ident: &Ident) -> Ident {
        let is_free = |candidate: &Ident| {
            !FIXED_PARAMS.iter().any(|fixed| candidate == fixed) && !self.taken.contains(candidate)
        };

        let mut candidate = format_ident!("__{}__", assoc_ident);
        let mut index: usize = 1;

        while !is_free(&candidate) {
            candidate = format_ident!("__{}{}__", assoc_ident, index);
            index += 1;
        }

        self.taken.push(candidate.clone());
        candidate
    }
}
