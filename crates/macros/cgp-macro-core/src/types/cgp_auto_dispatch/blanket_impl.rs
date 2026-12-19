use syn::{Ident, ImplItem, ImplItemFn, Item, ItemImpl, ItemTrait, Visibility};

use crate::functions::{override_item_span, parse_internal};
use crate::types::dispatch::{
    DispatchEntry, DispatchMacro, DispatchSpec, build_dispatch_items, receiver_records,
    validate_dispatch,
};

/// The walks of a `#[cgp_auto_dispatch]` trait and the blanket impl that starts them.
///
/// Postcondition: on `Ok((items, blanket_impl))`, `items` are the helper and walk traits with
/// their impls that [`build_dispatch_items`] gives the trait's [`DispatchSpec::for_plain_trait`]
/// specification, and `blanket_impl` is [`to_blanket_impl`] around their entry.
///
/// Errors: those of [`receiver_records`], then those of [`validate_dispatch`] in
/// `#[cgp_auto_dispatch]`'s wording.
pub fn to_plain_trait_dispatch(item_trait: &ItemTrait) -> syn::Result<(Vec<Item>, ItemImpl)> {
    let records = receiver_records(item_trait)?;
    validate_dispatch(item_trait, &records, DispatchMacro::AutoDispatch)?;

    let spec = DispatchSpec::for_plain_trait(item_trait, &records)?;
    let dispatch_items = build_dispatch_items(&spec)?;
    let blanket_impl = to_blanket_impl(item_trait, spec.param(), dispatch_items.entry)?;

    Ok((dispatch_items.items, blanket_impl))
}

/// The impl of `item_trait` for every `variants` around the walks' entry.
///
/// Precondition: `variants` is the dispatched parameter of the specification whose walks gave
/// `entry`, which bounds it, and which `item_trait`'s generics do not name.
///
/// Postcondition: the impl's generics are `variants` and then the entry's, with the entry's
/// predicates and, when the trait has supertraits, `variants: Supertraits`; its trait is
/// `item_trait` with its own parameters as arguments, its safety is the trait's, and its items
/// are the entry's associated types and then its methods, in order. Its boundary tokens take the
/// span of the trait's name, so an error on the impl points at the trait.
pub fn to_blanket_impl(
    item_trait: &ItemTrait,
    variants: &Ident,
    entry: DispatchEntry,
) -> syn::Result<ItemImpl> {
    let trait_ident = &item_trait.ident;
    let (_, type_generics, _) = item_trait.generics.split_for_impl();

    let mut generics = entry.generics;
    // `syn` emits lifetimes first, so the enum's parameter may lead the list.
    generics.params.insert(0, parse_internal!(#variants));

    // The impl meets the trait's supertraits only by requiring them of the enum, since the impl
    // covers every `variants`.
    let supertraits = &item_trait.supertraits;
    if !supertraits.is_empty() {
        generics
            .make_where_clause()
            .predicates
            .push(parse_internal!(#variants: #supertraits));
    }

    let mut items: Vec<ImplItem> = entry.assoc_items.into_iter().map(ImplItem::Type).collect();

    items.extend(entry.methods.into_iter().map(|method| {
        ImplItem::Fn(ImplItemFn {
            attrs: Vec::new(),
            vis: Visibility::Inherited,
            defaultness: None,
            sig: method.signature,
            block: method.body,
        })
    }));

    let blanket_impl = ItemImpl {
        attrs: Vec::new(),
        defaultness: None,
        unsafety: item_trait.unsafety,
        impl_token: Default::default(),
        generics,
        trait_: Some((
            None,
            parse_internal!(#trait_ident #type_generics),
            Default::default(),
        )),
        self_ty: Box::new(parse_internal!(#variants)),
        brace_token: Default::default(),
        items,
    };

    override_item_span(trait_ident.span(), &blanket_impl)
}
