use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit_mut::VisitMut;
use syn::{
    Error, Expr, FnArg, Ident, ImplItem, Item, ItemImpl, ItemTrait, Meta, Path, Signature,
    TraitItem, Type, parse_quote,
};

use crate::exports::{AsDyn, HasField, UseDyn};
use crate::functions::{
    arg_to_expr, arg_to_ident, parse_internal, signature_to_qualified_call_impl_item_fn,
    strip_parameter_mutability, trait_to_impl_item_type,
};
use crate::names::dyn_trait_ident;
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::provider_impl::ItemProviderImpl;
use crate::visitors::NameElidedLifetimes;

impl EvaluatedCgpComponent {
    /// The items `#[derive_dyn]` adds: the dyn-compatible trait and its `AsDyn` impl, or nothing
    /// for a component without the attribute. The `UseDyn` impl is a provider impl, so
    /// [`Self::to_use_dyn_provider_impl`] emits it with the other provider impls.
    pub fn to_dyn_items(&self) -> syn::Result<Vec<Item>> {
        if self.attributes.derive_dyn.is_none() {
            return Ok(Vec::new());
        }

        let dyn_trait = self.to_dyn_trait()?;
        let as_dyn_impl = to_as_dyn_impl(&self.provider_trait, &dyn_trait)?;

        Ok(vec![Item::Trait(dyn_trait), Item::Impl(as_dyn_impl)])
    }

    /// The `UseDyn` provider impl of a `#[derive_dyn]` component, or `None` without the attribute.
    pub fn to_use_dyn_provider_impl(&self) -> syn::Result<Option<ItemProviderImpl>> {
        if self.attributes.derive_dyn.is_none() {
            return Ok(None);
        }

        let dyn_trait = self.to_dyn_trait()?;
        let item_impl =
            to_use_dyn_impl(&self.provider_trait, &dyn_trait, &self.args.context_ident)?;

        Ok(Some(ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl,
        }))
    }

    /// The dyn-compatible trait, named by `#[derive_dyn(Name)]` or else `Dyn` followed by the
    /// provider trait's name, with a doc line that names the component and its key.
    pub fn to_dyn_trait(&self) -> syn::Result<ItemTrait> {
        let provider_ident = &self.provider_trait.ident;

        let dyn_ident = self
            .attributes
            .derive_dyn
            .as_ref()
            .and_then(|attribute| attribute.dyn_trait_ident.clone())
            .unwrap_or_else(|| dyn_trait_ident(provider_ident));

        let consumer_ident = &self.consumer_trait.ident;
        let component_ident = &self.args.component_name.ident;
        let doc = format!(
            "Dyn-compatible trait for [`{consumer_ident}`]. A context stores a value of it in a \
             field and wires [`{component_ident}`] to `UseDyn`."
        );

        to_dyn_trait(&self.provider_trait, &dyn_ident, &doc)
    }
}

/// Derives the dyn-compatible trait from the provider trait.
///
/// Postcondition: the result has `provider_trait`'s generics, `where` clause, items, and
/// attributes, under `dyn_ident`, with no supertraits, a `&self` receiver first in each method, no
/// default bodies, no `mut` on a parameter, and `doc` as a doc line of its own. An output that
/// leaves its lifetime out borrows from the context, and not from the new `&self`.
pub fn to_dyn_trait(
    provider_trait: &ItemTrait,
    dyn_ident: &Ident,
    doc: &str,
) -> syn::Result<ItemTrait> {
    let mut dyn_trait = provider_trait.clone();
    dyn_trait.ident = dyn_ident.clone();
    dyn_trait.supertraits = Punctuated::new();
    dyn_trait.colon_token = None;

    // Only a `#[doc = "…"]` string needs separating; `#[doc(hidden)]` adds no text.
    if dyn_trait
        .attrs
        .iter()
        .any(|attr| matches!(&attr.meta, Meta::NameValue(meta) if meta.path.is_ident("doc")))
    {
        dyn_trait.attrs.push(parse_quote!(#[doc = ""]));
    }

    dyn_trait.attrs.push(parse_quote!(#[doc = #doc]));

    for item in dyn_trait.items.iter_mut() {
        match item {
            TraitItem::Fn(method) => {
                method.default = None;
                method.semi_token = Some(Default::default());
                strip_parameter_mutability(&mut method.sig);
                tie_output_to_context(&mut method.sig);
                method.sig.inputs.insert(0, parse_internal!(&self));
            }
            TraitItem::Type(assoc_type) => assoc_type.default = None,
            _ => {}
        }
    }

    Ok(dyn_trait)
}

/// Names the lifetime of the context, `signature`'s first input, in an output that leaves its own
/// out, since Rust would tie the output to the `&self` that the dyn-compatible trait adds.
///
/// Postcondition: each elided lifetime of the output is the context's, which takes the name
/// `'__a__` when it has none. A signature without one in its output is unchanged.
fn tie_output_to_context(signature: &mut Signature) {
    let Some(FnArg::Typed(context)) = signature.inputs.first_mut() else {
        return;
    };
    let Type::Reference(reference) = &mut *context.ty else {
        return;
    };

    let named = reference
        .lifetime
        .clone()
        .filter(|lifetime| lifetime.ident != "_");
    let lifetime = named.clone().unwrap_or_else(|| parse_quote!('__a__));

    let mut output = signature.output.clone();
    NameElidedLifetimes { to: &lifetime }.visit_return_type_mut(&mut output);

    if output == signature.output {
        return;
    }

    signature.output = output;

    if named.is_none() {
        reference.lifetime = Some(lifetime.clone());
        signature.generics.params.insert(0, parse_quote!(#lifetime));
    }
}

/// The `AsDyn<__Provider__>` impl of the dyn-compatible trait, for every `__Provider__` of the
/// provider trait.
///
/// Postcondition: each method calls the provider trait's method of the same name on
/// `__Provider__`, by qualified call, with every argument but `&self`; each associated type is the
/// provider's.
pub fn to_as_dyn_impl(provider_trait: &ItemTrait, dyn_trait: &ItemTrait) -> syn::Result<ItemImpl> {
    let provider_path = trait_path(provider_trait)?;
    let dyn_path = trait_path(dyn_trait)?;
    let callee: Type = parse_internal!(__Provider__);

    let mut generics = dyn_trait.generics.clone();
    generics.params.push(parse_internal!(__Provider__));
    generics
        .make_where_clause()
        .predicates
        .push(parse_internal!(__Provider__: #provider_path));

    let mut items = Vec::new();

    for item in &dyn_trait.items {
        match item {
            TraitItem::Fn(method) => {
                let args = method
                    .sig
                    .inputs
                    .iter()
                    .filter(|input| matches!(input, FnArg::Typed(_)))
                    .map(arg_to_expr)
                    .collect::<syn::Result<Punctuated<Expr, Comma>>>()?;

                items.push(ImplItem::Fn(signature_to_qualified_call_impl_item_fn(
                    &method.sig,
                    &callee,
                    &provider_path,
                    &args,
                )?));
            }
            TraitItem::Type(assoc_type) => {
                let type_ident = &assoc_type.ident;
                items.push(ImplItem::Type(trait_to_impl_item_type(
                    assoc_type,
                    parse_internal!(<#callee as #provider_path>::#type_ident),
                )));
            }
            item => {
                return Err(Error::new_spanned(
                    item,
                    "a dyn-compatible trait has no such item",
                ));
            }
        }
    }

    Ok(ItemImpl {
        attrs: provider_trait.attrs.clone(),
        defaultness: None,
        unsafety: provider_trait.unsafety,
        impl_token: Default::default(),
        generics,
        trait_: Some((None, dyn_path, Default::default())),
        self_ty: Box::new(parse_internal!(#AsDyn<#callee>)),
        brace_token: Default::default(),
        items,
    })
}

/// The `UseDyn<__Tag__>` impl of the provider trait, which reads the dyn value from the context's
/// field `__Tag__` through any pointer that dereferences to it.
///
/// Precondition: each method of `provider_trait` takes the context, named by `context_ident`, as
/// its first parameter, which `#[derive_dyn]`'s checks ensure by accepting only `&self` methods.
///
/// Postcondition: each method calls the dyn-compatible trait's method of the same name on
/// `__Dyn__`, by qualified call, with the dereferenced field, the context, and the rest of its
/// arguments; each associated type is the dyn value's.
pub fn to_use_dyn_impl(
    provider_trait: &ItemTrait,
    dyn_trait: &ItemTrait,
    context_ident: &Ident,
) -> syn::Result<ItemImpl> {
    let provider_path = trait_path(provider_trait)?;
    let dyn_path = trait_path(dyn_trait)?;
    let callee: Type = parse_internal!(__Dyn__);

    let mut generics = provider_trait.generics.clone();
    generics.params.push(parse_internal!(__Tag__));
    generics.params.push(parse_internal!(__Value__));
    generics.params.push(parse_internal!(__Dyn__));

    let predicates = &mut generics.make_where_clause().predicates;
    predicates.push(parse_internal!(#context_ident: #HasField<__Tag__, Value = __Value__>));
    predicates.push(parse_internal!(__Value__: ::core::ops::Deref<Target = __Dyn__>));
    predicates.push(parse_internal!(__Dyn__: ?Sized + #dyn_path));

    let mut items = Vec::new();

    for item in &provider_trait.items {
        match item {
            TraitItem::Fn(method) => {
                let mut inputs = method.sig.inputs.iter();

                let context_arg = inputs.next().ok_or_else(|| {
                    Error::new_spanned(&method.sig, "a `UseDyn` method needs the context first")
                })?;
                let context = arg_to_ident(context_arg)?;

                let mut args: Punctuated<Expr, Comma> = Punctuated::new();
                args.push(parse_internal! {
                    ::core::ops::Deref::deref(
                        #HasField::get_field(#context, ::core::marker::PhantomData::<__Tag__>)
                    )
                });
                args.push(parse_internal!(#context));

                for input in inputs {
                    args.push(arg_to_expr(input)?);
                }

                items.push(ImplItem::Fn(signature_to_qualified_call_impl_item_fn(
                    &method.sig,
                    &callee,
                    &dyn_path,
                    &args,
                )?));
            }
            TraitItem::Type(assoc_type) => {
                let type_ident = &assoc_type.ident;
                items.push(ImplItem::Type(trait_to_impl_item_type(
                    assoc_type,
                    parse_internal!(<#callee as #dyn_path>::#type_ident),
                )));
            }
            item => {
                return Err(Error::new_spanned(
                    item,
                    "a dyn-compatible trait has no such item",
                ));
            }
        }
    }

    Ok(ItemImpl {
        attrs: provider_trait.attrs.clone(),
        defaultness: None,
        unsafety: provider_trait.unsafety,
        impl_token: Default::default(),
        generics,
        trait_: Some((None, provider_path, Default::default())),
        self_ty: Box::new(parse_internal!(#UseDyn<__Tag__>)),
        brace_token: Default::default(),
        items,
    })
}

/// The path `Trait<Params..>` that names `item_trait` with its own generic parameters.
fn trait_path(item_trait: &ItemTrait) -> syn::Result<Path> {
    let ident = &item_trait.ident;
    let type_generics = item_trait.generics.split_for_impl().1;
    Ok(parse_internal!(#ident #type_generics))
}
