use syn::{GenericParam, ItemImpl, ItemTrait, Path, Type, WherePredicate};

use crate::functions::{parse_internal, trait_items_to_delegated_impl_items};

/// An impl of a component's trait whose items only call the same items of another type.
///
/// The consumer impl, the provider blanket impl, and the impls for `UseContext`, `RedirectLookup`,
/// and a `#[derive_delegate]` wrapper are the same but for these fields.
pub struct ForwardingImpl<'a> {
    /// The trait that the impl is for, whose items, generics, and attributes the impl takes.
    pub item_trait: &'a ItemTrait,
    /// The type that the impl is for, such as `UseContext`.
    pub self_type: Type,
    /// The type whose items are called, such as `<__Provider__ as DelegateComponent<K>>::Delegate`.
    pub callee: Type,
    /// The callee's trait that has the items, through which each type and const is read.
    pub call_trait: Path,
    /// The parameters that the impl adds in front of the trait's own.
    pub leading_params: Vec<GenericParam>,
    /// The parameters that the impl adds behind the trait's own.
    pub trailing_params: Vec<GenericParam>,
    /// The bounds that the impl adds behind the trait's own, which make the calls valid.
    pub predicates: Vec<WherePredicate>,
}

impl ForwardingImpl<'_> {
    /// Builds the impl.
    pub fn into_item_impl(self) -> syn::Result<ItemImpl> {
        let item_trait = self.item_trait;

        let items =
            trait_items_to_delegated_impl_items(&item_trait.items, &self.callee, &self.call_trait)?;

        let trait_name = &item_trait.ident;
        let type_generics = item_trait.generics.split_for_impl().1;
        let trait_path: Path = parse_internal!(#trait_name #type_generics);

        let mut generics = item_trait.generics.clone();

        // A parameter may stand in front of a lifetime here, because `syn::Generics::to_tokens`
        // emits the lifetimes first. See cgp-knowledge-base/cgp/implementation/README.md,
        // "Generic-parameter insertion and lifetime ordering".
        for (index, param) in self.leading_params.into_iter().enumerate() {
            generics.params.insert(index, param);
        }

        generics.params.extend(self.trailing_params);
        generics
            .make_where_clause()
            .predicates
            .extend(self.predicates);

        Ok(ItemImpl {
            attrs: item_trait.attrs.clone(),
            defaultness: None,
            unsafety: item_trait.unsafety,
            impl_token: Default::default(),
            generics,
            trait_: Some((None, trait_path, Default::default())),
            self_ty: Box::new(self.self_type),
            brace_token: Default::default(),
            items,
        })
    }
}
