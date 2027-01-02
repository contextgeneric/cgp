use core::iter;

use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{
    Error, Expr, FnArg, Ident, ImplItem, Item, ItemImpl, ItemTrait, Path, Signature, TraitItem,
    Type,
};

use crate::exports::UseDynDispatch;
use crate::functions::{
    arg_to_expr, parse_internal, push_doc_line, signature_to_qualified_call_impl_item_fn,
    strip_parameter_mutability, trait_path, trait_to_impl_item_type,
};
use crate::names::{dyn_dispatch_method_ident, dyn_dispatch_trait_ident};
use crate::types::cgp_component::EvaluatedCgpComponent;
use crate::types::dispatch::{
    DynDispatchMethod, DynDispatchSpec, erase_dispatched_param, without_relaxed_bounds,
};
use crate::types::provider_impl::ItemProviderImpl;

impl EvaluatedCgpComponent {
    /// The items `#[derive_dyn_dispatch]` adds: the dyn-compatible trait and its blanket impl, or
    /// nothing for a component without the attribute. The `UseDynDispatch` impl is a provider
    /// impl, so [`Self::to_use_dyn_dispatch_provider_impl`] emits it with the other provider
    /// impls.
    pub fn to_dyn_dispatch_items(&self) -> syn::Result<Vec<Item>> {
        let Some(spec) = &self.dyn_dispatch else {
            return Ok(Vec::new());
        };

        let dyn_trait = self.to_dyn_dispatch_trait(spec)?;
        let blanket_impl = to_dyn_dispatch_blanket_impl(
            &self.provider_trait,
            &trait_path(&self.consumer_trait)?,
            &dyn_trait,
            &self.args.context_ident,
            spec,
        )?;

        Ok(vec![Item::Trait(dyn_trait), Item::Impl(blanket_impl)])
    }

    /// The `UseDynDispatch` provider impl of a `#[derive_dyn_dispatch]` component, or `None`
    /// without the attribute.
    pub fn to_use_dyn_dispatch_provider_impl(&self) -> syn::Result<Option<ItemProviderImpl>> {
        let Some(spec) = &self.dyn_dispatch else {
            return Ok(None);
        };

        let dyn_trait = self.to_dyn_dispatch_trait(spec)?;

        Ok(Some(ItemProviderImpl {
            component_type: self.args.component_name.to_type(),
            item_impl: to_use_dyn_dispatch_impl(&self.provider_trait, &dyn_trait, spec)?,
        }))
    }

    /// The dyn-compatible trait, named by `#[derive_dyn_dispatch(Name)]` or else `DynDispatch`
    /// followed by the provider trait's name, with a doc line that names the component and its
    /// key.
    pub fn to_dyn_dispatch_trait(&self, spec: &DynDispatchSpec) -> syn::Result<ItemTrait> {
        let dyn_ident = self
            .attributes
            .derive_dyn_dispatch
            .as_ref()
            .and_then(|attribute| attribute.dyn_trait_ident.clone())
            .unwrap_or_else(|| dyn_dispatch_trait_ident(&self.provider_trait.ident));

        let consumer_ident = &self.consumer_trait.ident;
        let component_ident = &self.args.component_name.ident;
        let doc = format!(
            "Dyn-compatible trait for the values that a context can pass to [`{consumer_ident}`]. \
             A context wires [`{component_ident}`] to `UseDynDispatch` for a pointer to a trait \
             object of it, such as a `Box`."
        );

        to_dyn_dispatch_trait(&self.provider_trait, spec, &dyn_ident, &doc)
    }
}

/// Derives the dyn-compatible trait of the dispatched values from the provider trait.
///
/// Precondition: `spec` describes the component of `provider_trait`.
///
/// Postcondition: the result has the attributes and the items of `provider_trait` under
/// `dyn_ident`, the generics and the supertraits that [`erase_dispatched_param`] gives, the
/// signatures of [`to_dyn_dispatch_signature`], no default bodies, and `doc` as a doc line of its
/// own.
pub fn to_dyn_dispatch_trait(
    provider_trait: &ItemTrait,
    spec: &DynDispatchSpec,
    dyn_ident: &Ident,
    doc: &str,
) -> syn::Result<ItemTrait> {
    let erased = erase_dispatched_param(&provider_trait.generics, spec.param());

    let mut dyn_trait = provider_trait.clone();
    dyn_trait.ident = dyn_ident.clone();
    dyn_trait.generics = erased.generics;
    dyn_trait.colon_token = (!erased.supertraits.is_empty()).then(Default::default);
    dyn_trait.supertraits = erased.supertraits;
    push_doc_line(&mut dyn_trait.attrs, doc);

    for item in &mut dyn_trait.items {
        match item {
            TraitItem::Fn(method) => {
                let marked = spec.method(&method.sig.ident)?;
                method.sig = to_dyn_dispatch_signature(&method.sig, marked)?;
                method.default = None;
                method.semi_token = Some(Default::default());
            }
            TraitItem::Type(assoc_type) => assoc_type.default = None,
            _ => {}
        }
    }

    Ok(dyn_trait)
}

/// The signature of the dyn method for `signature`, a method of the provider trait.
///
/// Precondition: `marked` describes `signature`.
///
/// Postcondition: the name has the prefix `dyn_`; the receiver borrows as the marked argument
/// does, with its lifetime; the other inputs follow in their order, without `mut`; the rest is that
/// of `signature`.
pub fn to_dyn_dispatch_signature(
    signature: &Signature,
    marked: &DynDispatchMethod,
) -> syn::Result<Signature> {
    let DynDispatchMethod {
        lifetime,
        mutability,
        ..
    } = marked;

    let receiver: FnArg = parse_internal!(& #lifetime #mutability self);
    let others = other_inputs(signature, marked).cloned();

    let mut dyn_signature = signature.clone();
    dyn_signature.ident = dyn_dispatch_method_ident(&signature.ident);
    dyn_signature.inputs = iter::once(receiver).chain(others).collect();
    strip_parameter_mutability(&mut dyn_signature);

    Ok(dyn_signature)
}

/// The inputs of `signature` other than the marked one, in their order.
fn other_inputs<'a>(
    signature: &'a Signature,
    marked: &'a DynDispatchMethod,
) -> impl Iterator<Item = &'a FnArg> {
    signature
        .inputs
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != marked.index)
        .map(|(_, input)| input)
}

/// The impl of the dyn-compatible trait for every value that the context can pass to the consumer
/// trait at `consumer_path`.
///
/// Precondition: `dyn_trait` is the result of [`to_dyn_dispatch_trait`] for `provider_trait` and
/// `spec`; `context_ident` names the context in `provider_trait`.
///
/// Postcondition: each dyn method calls the method of the consumer trait that it came from on the
/// context, by qualified call, with `self` at the marked position and every other argument at its
/// own; each associated type is the consumer trait's. The value's type is sized, also where the
/// component allows an unsized one, since only a sized value becomes a trait object.
pub fn to_dyn_dispatch_blanket_impl(
    provider_trait: &ItemTrait,
    consumer_path: &Path,
    dyn_trait: &ItemTrait,
    context_ident: &Ident,
    spec: &DynDispatchSpec,
) -> syn::Result<ItemImpl> {
    let param = spec.param();
    let callee: Type = parse_internal!(#context_ident);

    let mut generics = without_relaxed_bounds(&provider_trait.generics, param);
    generics
        .make_where_clause()
        .predicates
        .push(parse_internal!(#context_ident: #consumer_path));

    let items = to_impl_items(provider_trait, &callee, consumer_path, |signature| {
        let marked = spec.method(&signature.ident)?;

        let args = signature
            .inputs
            .iter()
            .enumerate()
            .map(|(index, input)| {
                if index == marked.index {
                    Ok(parse_internal!(self))
                } else {
                    arg_to_expr(input)
                }
            })
            .collect::<syn::Result<_>>()?;

        Ok(ForwardedCall {
            signature: to_dyn_dispatch_signature(signature, marked)?,
            callee_method: signature.ident.clone(),
            args,
        })
    })?;

    Ok(ItemImpl {
        attrs: provider_trait.attrs.clone(),
        defaultness: None,
        unsafety: provider_trait.unsafety,
        impl_token: Default::default(),
        generics,
        trait_: Some((None, trait_path(dyn_trait)?, Default::default())),
        self_ty: Box::new(parse_internal!(#param)),
        brace_token: Default::default(),
        items,
    })
}

/// The `UseDynDispatch` impl of the provider trait, for any pointer that dereferences to a value
/// of the dyn-compatible trait.
///
/// Precondition: as for [`to_dyn_dispatch_blanket_impl`].
///
/// Postcondition: each method calls its dyn method on the target of the marked argument, by
/// qualified call, with the value behind the pointer and then every other argument in order; each
/// associated type is the target's. The pointer implements `DerefMut` when a method borrows it
/// exclusively.
pub fn to_use_dyn_dispatch_impl(
    provider_trait: &ItemTrait,
    dyn_trait: &ItemTrait,
    spec: &DynDispatchSpec,
) -> syn::Result<ItemImpl> {
    let param = spec.param();
    let dyn_path = trait_path(dyn_trait)?;

    // The bound names the target in place of a parameter for it: with a parameter, Rust could not
    // prove that the target outlives a borrow of the pointer, which an output may keep (`E0309`).
    let callee: Type = parse_internal!(<#param as ::core::ops::Deref>::Target);

    let mut generics = provider_trait.generics.clone();
    let predicates = &mut generics.make_where_clause().predicates;
    predicates.push(parse_internal!(#param: ::core::ops::Deref<Target: #dyn_path>));

    if spec.needs_deref_mut() {
        predicates.push(parse_internal!(#param: ::core::ops::DerefMut));
    }

    let items = to_impl_items(provider_trait, &callee, &dyn_path, |signature| {
        let marked = spec.method(&signature.ident)?;
        let pointer = arg_to_expr(&signature.inputs[marked.index])?;

        let value: Expr = match marked.mutability {
            Some(_) => parse_internal!(::core::ops::DerefMut::deref_mut(#pointer)),
            None => parse_internal!(::core::ops::Deref::deref(#pointer)),
        };

        let args = iter::once(Ok(value))
            .chain(other_inputs(signature, marked).map(arg_to_expr))
            .collect::<syn::Result<_>>()?;

        Ok(ForwardedCall {
            signature: signature.clone(),
            callee_method: dyn_dispatch_method_ident(&signature.ident),
            args,
        })
    })?;

    Ok(ItemImpl {
        attrs: provider_trait.attrs.clone(),
        defaultness: None,
        unsafety: provider_trait.unsafety,
        impl_token: Default::default(),
        generics,
        trait_: Some((None, trait_path(provider_trait)?, Default::default())),
        self_ty: Box::new(parse_internal!(#UseDynDispatch)),
        brace_token: Default::default(),
        items,
    })
}

/// An impl method with `signature`, whose body calls `callee_method` with `args`.
struct ForwardedCall {
    signature: Signature,
    callee_method: Ident,
    args: Punctuated<Expr, Comma>,
}

/// The items of an impl that forwards each item of `provider_trait` to the trait at `callee_path`
/// on `callee`: each method as `forward` says for its signature, and each associated type to the
/// one of its name.
fn to_impl_items(
    provider_trait: &ItemTrait,
    callee: &Type,
    callee_path: &Path,
    forward: impl Fn(&Signature) -> syn::Result<ForwardedCall>,
) -> syn::Result<Vec<ImplItem>> {
    let to_impl_item = |item: &TraitItem| match item {
        TraitItem::Fn(method) => {
            let call = forward(&method.sig)?;

            Ok(ImplItem::Fn(signature_to_qualified_call_impl_item_fn(
                &call.signature,
                callee,
                callee_path,
                &call.callee_method,
                &call.args,
            )?))
        }
        TraitItem::Type(assoc_type) => {
            let type_ident = &assoc_type.ident;

            Ok(ImplItem::Type(trait_to_impl_item_type(
                assoc_type,
                parse_internal!(<#callee as #callee_path>::#type_ident),
            )))
        }
        item => Err(Error::new_spanned(
            item,
            "a dyn-compatible trait has no such item",
        )),
    };

    provider_trait.items.iter().map(to_impl_item).collect()
}
