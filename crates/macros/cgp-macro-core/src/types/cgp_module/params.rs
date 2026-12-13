use std::collections::{BTreeMap, BTreeSet};

use syn::Ident;

/// The direct mentions of one module type, read from its body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeMentions {
    /// The module type's name.
    pub ident: Ident,
    /// The names among `Self`, the abstract-type aliases, and the type and const `#[generics]`
    /// parameters that the body names.
    pub params: BTreeSet<Ident>,
    /// The module types the body names, itself included when it names itself.
    pub module_types: BTreeSet<Ident>,
}

/// Each module type's inferred parameters: the members of `order` that its body names, directly or
/// through other module types, in `order`'s order.
///
/// `order` lists `Self`, which stands for the context, then the `#[use_type]` aliases, then the
/// type and const `#[generics]` parameters.
///
/// Precondition: the `ident`s of `mentions` are distinct, and `order` has no duplicates; the
/// module's collision checks establish both.
/// Postcondition: the result has one entry per element of `mentions`, and the entry of `T` holds
/// exactly the members of `order` reachable from `T` through `module_types` edges and then a
/// `params` mention, in `order`'s order; a mention of a type outside `mentions`, and a `params`
/// member outside `order`, add nothing.
pub fn infer_module_type_params(
    mentions: &[TypeMentions],
    order: &[Ident],
) -> BTreeMap<Ident, Vec<Ident>> {
    let mut sets: BTreeMap<&Ident, BTreeSet<&Ident>> = mentions
        .iter()
        .map(|mention| (&mention.ident, mention.params.iter().collect()))
        .collect();

    // Invariant: each set holds only parameters reachable from its type. A pass that changes
    // nothing shows every set closed under its type's module-type mentions, so each set then holds
    // every parameter reachable from its type. The sets only grow, within the parameters the
    // mentions name, so the loop ends.
    loop {
        let mut changed = false;

        for mention in mentions {
            for other in &mention.module_types {
                let inherited: Vec<&Ident> =
                    sets.get(other).into_iter().flatten().copied().collect();
                let own = sets
                    .get_mut(&mention.ident)
                    .expect("every module type has a set");
                for param in inherited {
                    changed |= own.insert(param);
                }
            }
        }

        if !changed {
            break;
        }
    }

    sets.into_iter()
        .map(|(ident, set)| {
            let ordered = order
                .iter()
                .filter(|param| set.contains(param))
                .cloned()
                .collect();
            (ident.clone(), ordered)
        })
        .collect()
}

/// Each module type's parameters once it captures: the members of `reached` that are not module
/// generics, in their order, then every member of `module_generics`, in its order.
///
/// `reached` is the result of [`infer_module_type_params`], whose lists hold `Self`, the abstract
/// types, and the type and const module generics each type reaches. A type captures when it reaches
/// any of them, or when the module has `#[generics]`, since every type of a generic module takes
/// every module generic; the user places the ones a type does not use in `PhantomData`. The
/// module's lifetimes are not among `module_generics`: `ModuleTypeNames::new` gives them to every
/// type of the module.
///
/// Postcondition: with `module_generics` empty, the result equals `reached`; otherwise every entry
/// ends with exactly `module_generics`, in order, after the entry's other members of `reached`.
pub fn capture_module_generics(
    reached: BTreeMap<Ident, Vec<Ident>>,
    module_generics: &[Ident],
) -> BTreeMap<Ident, Vec<Ident>> {
    reached
        .into_iter()
        .map(|(ident, params)| {
            if module_generics.is_empty() {
                return (ident, params);
            }

            let captured = params
                .into_iter()
                .filter(|param| !module_generics.contains(param))
                .chain(module_generics.iter().cloned())
                .collect();
            (ident, captured)
        })
        .collect()
}
