use proc_macro2::TokenStream;
use quote::quote;
use syn::visit_mut::VisitMut;
use syn::{Ident, Type, TypePath, WherePredicate};

use crate::functions::parse_internal;
use crate::types::attributes::{UseTypeAttribute, UseTypeIdent};
use crate::visitors::SubstituteAbstractTypes;

/// Derive the impl-side `where` predicates a set of `#[use_type]` specs
/// contributes: one `Context: Trait` bound per spec, carrying any type-equality
/// (`= T`) pins and `open` pins as associated-type bindings on the trait. The specs must already be
/// grounded (see [`ground_specs`](super::grounding::ground_specs)), so this reads
/// each `context_type` and `trait_path` directly rather than re-resolving aliases.
pub fn derive_use_type_predicates(specs: &[UseTypeAttribute]) -> syn::Result<Vec<WherePredicate>> {
    let mut predicates = Vec::new();

    for use_type in specs.iter() {
        // The pins become associated-type bindings on the trait, which
        // `to_bound_tokens` merges into whatever generic arguments the trait path
        // already carries. An empty binding list renders the path unchanged, so the
        // pinned and unpinned cases are one path through this code.
        let bindings: Vec<TokenStream> = find_type_equalities(use_type, specs)
            .into_iter()
            .map(|(assoc, equal_target)| quote! { #assoc = #equal_target })
            .collect();

        let trait_bound = use_type.trait_path.to_bound_tokens(&bindings);
        let context_type = &use_type.context_type;

        predicates.push(parse_internal! {
            #context_type: #trait_bound
        });
    }

    Ok(predicates)
}

/// Reject two imports that resolve to the same bare identifier or alias, across
/// every spec *and within a single braced list*. A shared alias would make the
/// substitution silently pick the first match and drop the rest, so it is an
/// error regardless of which host macro drives the import.
pub fn forbid_duplicate_aliases(specs: &[UseTypeAttribute]) -> syn::Result<()> {
    let idents: Vec<&UseTypeIdent> = specs
        .iter()
        .flat_map(|spec| spec.type_idents.iter())
        .collect();

    for (index, current) in idents.iter().enumerate() {
        for other in idents.iter().skip(index + 1) {
            if current.alias_ident() == other.alias_ident() {
                return Err(syn::Error::new_spanned(
                    &other.type_ident,
                    "Multiple abstract types cannot share the same identifier or alias",
                ));
            }
        }
    }

    Ok(())
}

/// The bindings of `current_spec`'s pinned types: the associated type each one names, with an open
/// import's own arguments, and the type it equals.
fn find_type_equalities(
    current_spec: &UseTypeAttribute,
    specs: &[UseTypeAttribute],
) -> Vec<(TokenStream, Type)> {
    current_spec
        .type_idents
        .iter()
        .filter_map(|current_type_ident| {
            if current_type_ident.open {
                Some(open_equality(current_spec, current_type_ident))
            } else {
                find_type_equality(current_type_ident, specs)
                    .map(|(ident, target)| (quote! { #ident }, target))
            }
        })
        .collect()
}

/// The pin of an `open` import: the type, with its own arguments, equals the module's alias of the
/// same name over the spec's context and arguments, as `Amount = Amount<Self>` or
/// `Tagged<V> = Tagged<Self, u8, V>` for `Tags<u8>.{open Tagged<V>}`.
///
/// Precondition: `spec` is grounded, so its context and arguments are already qualified
/// projections wherever they named an import, and the alias's arguments need no further
/// substitution.
fn open_equality(spec: &UseTypeAttribute, type_ident: &UseTypeIdent) -> (TokenStream, Type) {
    let alias_path = spec.open_alias_path(type_ident, false);
    let ident = &type_ident.type_ident;
    let args = &type_ident.args;

    (
        quote! { #ident #args },
        Type::Path(TypePath {
            qself: None,
            path: alias_path,
        }),
    )
}

/// Ground one `= T` pin: rewrite every imported alias appearing *anywhere
/// inside* the pin's right-hand side into its fully-qualified projection, so
/// `{Transaction = Tx<Db>}` grounds its nested `Db` exactly as
/// `{HashedPassword = Password}` grounds a bare one. Substituting through the
/// shared visitor rather than comparing the whole type is what makes the two
/// cases one rule — the right-hand side is an ordinary type, and an alias is
/// resolved wherever it occurs in it.
///
/// The pinned alias itself is excluded from the substitution set, so a
/// degenerate self-pin (`{Foo = Foo}`) stays the unresolved-name error it
/// already was rather than silently becoming a vacuous bound.
fn find_type_equality(
    current_ident: &UseTypeIdent,
    specs: &[UseTypeAttribute],
) -> Option<(Ident, Type)> {
    let mut equal_target = current_ident.equals.clone()?;

    let others = specs_excluding_alias(specs, current_ident.alias_ident());
    SubstituteAbstractTypes::new(&others).visit_type_mut(&mut equal_target);

    Some((current_ident.type_ident.clone(), equal_target))
}

/// The grounded specs with one alias dropped, for substituting inside that
/// alias's own equality pin.
fn specs_excluding_alias(specs: &[UseTypeAttribute], alias: &Ident) -> Vec<UseTypeAttribute> {
    specs
        .iter()
        .map(|spec| {
            let mut spec = spec.clone();
            spec.type_idents
                .retain(|type_ident| type_ident.alias_ident() != alias);
            spec
        })
        .collect()
}
