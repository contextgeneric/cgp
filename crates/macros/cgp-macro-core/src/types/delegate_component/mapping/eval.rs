use proc_macro2::Span;
use syn::{GenericParam, Generics, ItemImpl, Type, WherePredicate};

use crate::exports::{DelegateComponent, IsProviderFor};
use crate::functions::{
    merge_generics, override_item_span, override_synthesized_span, parse_internal,
};

/// The flat form every key, value, and statement collapses to; it renders the
/// impl pair for one wiring entry.
pub struct EvaluatedDelegateEntry {
    /// The table type.
    pub table_type: Type,
    /// The entry's generics.
    pub generics: Generics,
    /// The component key.
    pub key: Type,
    /// The provider value.
    pub value: Type,
    /// The span the entry's impls are re-spanned onto, so a coherence conflict is
    /// reported on the entry the user wrote. Sourced from the key's original token
    /// rather than the (possibly synthesized) `key` type — see `respan_impl`.
    pub span: Span,
    /// Where the synthesized tokens of the `type Delegate = …;` item and of the
    /// `IsProviderFor` impl's bound on the value go, when the value mixes them with the
    /// user's. Two values do: the projection of a `->` entry and the `UseType` of a `type`
    /// statement. An error on such a value, as when the other table lacks the key, would
    /// otherwise span the whole block. `None` leaves the tokens as built.
    pub delegate_span: Option<Span>,
    /// Where the `IsProviderFor` impl's `__Context__` and `__Params__: ?Sized` parameters go
    /// for a `->` entry. rustc reports a false global bound at the first `where` predicate
    /// whose span contains it, and an inline parameter bound is such a predicate, so this
    /// span must not contain `delegate_span`, or the parameter would claim the entry's
    /// errors. `None` leaves the parameters as built.
    pub params_span: Option<Span>,
    /// A bound on the entry itself, which stands on the impl that holds the `Delegate` and not
    /// on the `IsProviderFor` impl. On both, the compiler would report an unmet bound twice.
    pub guard: Option<WherePredicate>,
}

/// Lower a construct into a single evaluated entry.
pub trait EvalDelegateEntry {
    /// Lowers the construct.
    fn eval_entry(&self, table_type: &Type) -> syn::Result<EvaluatedDelegateEntry>;
}

/// Lower a construct into a flat list of evaluated entries (a key or statement
/// may expand to several).
pub trait EvalDelegateEntries {
    /// Lowers the construct.
    fn eval_entries(&self, table_type: &Type) -> syn::Result<Vec<EvaluatedDelegateEntry>>;
}

impl EvaluatedDelegateEntry {
    /// The generics of the impl that holds the `Delegate`: those of the table and of the entry,
    /// with the entry's guard.
    fn merge_guarded_generics(&self, outer_generics: &Generics) -> Generics {
        let mut generics = merge_generics(outer_generics, &self.generics);

        if let Some(guard) = &self.guard {
            generics.make_where_clause().predicates.push(guard.clone());
        }

        generics
    }

    /// Emits `impl DelegateComponent<Key> for TableType { type Delegate = Value; }`.
    pub fn build_delegate_component_impl(
        &self,
        outer_generics: &Generics,
    ) -> syn::Result<ItemImpl> {
        let table_type = &self.table_type;

        let generics = self.merge_guarded_generics(outer_generics);

        let key = &self.key;
        let value = &self.value;

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let mut item_impl: ItemImpl = parse_internal! {
            impl #impl_generics
                #DelegateComponent< #key >
                for #table_type
            #where_clause
            {
                type Delegate = #value;
            }
        };

        if let Some(delegate_span) = self.delegate_span {
            for item in item_impl.items.iter_mut() {
                *item = override_synthesized_span(delegate_span, item)?;
            }
        }

        self.respan_impl(item_impl)
    }

    /// Emits the forwarding `IsProviderFor<Key, __Context__, __Params__>` impl,
    /// bounded on the value being a provider for the same key so a missing
    /// transitive dependency stays diagnosable. `__Params__` is `?Sized`, as on
    /// the trait, so a component used at an unsized parameter (`str`, making the
    /// params tuple `(Life<'a>, str)` unsized) still resolves through the table.
    pub fn build_is_provider_for_impl(&self, outer_generics: &Generics) -> syn::Result<ItemImpl> {
        let table_type = &self.table_type;

        let mut generics = merge_generics(outer_generics, &self.generics);

        let key = &self.key;
        let value = &self.value;

        let mut context_param: GenericParam = parse_internal!(__Context__);
        let mut params_param: GenericParam = parse_internal!(__Params__: ?Sized);

        // Left spanning the whole block, `__Params__: ?Sized` would claim a `->` entry's
        // false-bound errors; see `params_span`.
        if let Some(params_span) = self.params_span {
            context_param = override_synthesized_span(params_span, &context_param)?;
            params_param = override_synthesized_span(params_span, &params_param)?;
        }

        generics.params.push(context_param);
        generics.params.push(params_param);

        let mut provider_bound: WherePredicate = parse_internal! {
            #value: #IsProviderFor<#key, __Context__, __Params__>
        };

        // A `->` entry's bound is ill-formed when the table lacks the key, so its
        // synthesized tokens go where the `type Delegate` item's do.
        if let Some(delegate_span) = self.delegate_span {
            provider_bound = override_synthesized_span(delegate_span, &provider_bound)?;
        }

        generics.make_where_clause().predicates.push(provider_bound);

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let item_impl = parse_internal! {
            impl #impl_generics
                #IsProviderFor< #key, __Context__, __Params__ >
                for #table_type
            #where_clause
            {}
        };

        self.respan_impl(item_impl)
    }

    /// Re-span the generated impl onto the entry's own span (`self.span`, the
    /// key's source token) so a coherence conflict (`E0119`) between two entries
    /// mapping the same key is reported on the offending entry rather than on the
    /// whole `delegate_components!` block — the impl's `impl`/`{ … }` boundary
    /// otherwise carries the macro's `call_site` span, which spans the entire
    /// invocation. Using the carried span rather than `self.key.span()` keeps a
    /// synthesized key (an `@`-path's `PathCons<..>` nest, whose tokens are all
    /// `call_site`-spanned) pointing at what the user wrote.
    ///
    /// [`override_item_span`] moves only the impl's boundary tokens, so every
    /// interior token — the wired provider (`self.value`), the target type, a
    /// per-entry generic, and each synthesized reference like `IsProviderFor` —
    /// keeps its own span. That keeps the user's tokens navigable in an IDE
    /// (an editor maps by source range, so a synthesized reference re-spanned onto
    /// the key would hijack go-to-definition on that key) and keeps a per-entry
    /// generic's unconstrained-parameter `E0207` pointing at the `<T>` the user
    /// wrote rather than the key.
    fn respan_impl(&self, item_impl: ItemImpl) -> syn::Result<ItemImpl> {
        override_item_span(self.span, &item_impl)
    }

    /// Emits `impl namespace_trait for Key { type Delegate = Value; }`, used by
    /// the namespace preset machinery instead of a direct `DelegateComponent` impl.
    pub fn build_namespace_impl(
        &self,
        namespace_trait: &Type,
        outer_generics: &Generics,
    ) -> syn::Result<ItemImpl> {
        let generics = self.merge_guarded_generics(outer_generics);

        let key = &self.key;
        let value = &self.value;

        let (impl_generics, _, where_clause) = generics.split_for_impl();

        let item_impl = parse_internal! {
            impl #impl_generics
                #namespace_trait
                for #key
            #where_clause
            {
                type Delegate = #value;
            }
        };

        // Re-span like the `DelegateComponent`/`IsProviderFor` impls, so a
        // coherence conflict between two namespace entries mapping the same key
        // is reported on the offending entry rather than the whole
        // `cgp_namespace!` block — critical for a path key, whose synthesized
        // `PathCons<..>` key type otherwise carries the macro's `call_site` span.
        self.respan_impl(item_impl)
    }
}
