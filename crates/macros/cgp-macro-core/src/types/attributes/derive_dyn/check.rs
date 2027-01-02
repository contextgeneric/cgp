use syn::visit::{self, Visit};
use syn::{
    Error, FnArg, GenericParam, ItemTrait, ReturnType, Signature, TraitItem, TraitItemFn,
    TypeImplTrait, TypeParamBound,
};

/// The attribute that the messages of this file's checks name for a `#[derive_dyn]` component.
const ATTRIBUTE: &str = "`#[derive_dyn]`";

/// Rejects a component that `#[derive_dyn]` cannot serve, before anything is generated.
///
/// Precondition: each method of `consumer_trait` keeps the receiver, generics, and argument and
/// return types the user wrote, before any attribute below `#[cgp_component]` desugars it, so an
/// `async fn` is still an `async fn`; `#[extend]` and `#[use_type]` may have rewritten the trait.
///
/// Postcondition: `Ok` exactly when every method passes [`check_dyn_method`] and the trait has no
/// associated const and no generic associated type.
pub fn check_dyn_component(consumer_trait: &ItemTrait) -> syn::Result<()> {
    for item in &consumer_trait.items {
        match item {
            TraitItem::Fn(method) => check_dyn_method(method)?,
            item => check_dyn_assoc_item(item, ATTRIBUTE)?,
        }
    }

    Ok(())
}

/// Rejects a consumer method that the dyn-compatible trait of `#[derive_dyn]` cannot carry.
///
/// Postcondition: `Ok` exactly when `method` passes [`check_dyn_receiver`] and
/// [`check_dyn_signature`].
pub fn check_dyn_method(method: &TraitItemFn) -> syn::Result<()> {
    check_dyn_receiver(&method.sig)?;
    check_dyn_signature(&method.sig, ATTRIBUTE)
}

/// Rejects a receiver through which `UseDyn` cannot read the dyn value.
///
/// Postcondition: `Ok` exactly when `signature` has a `&self` receiver of any lifetime, written
/// without a type.
pub fn check_dyn_receiver(signature: &Signature) -> syn::Result<()> {
    match signature.receiver() {
        None => Err(Error::new_spanned(
            signature,
            "`#[derive_dyn]` needs a `&self` receiver on each method, since `UseDyn` reads the \
             dyn value from the context",
        )),
        Some(receiver)
            if receiver.colon_token.is_some()
                || receiver.reference.is_none()
                || receiver.mutability.is_some() =>
        {
            Err(Error::new_spanned(
                receiver,
                "`#[derive_dyn]` accepts only methods with a `&self` receiver",
            ))
        }
        Some(_) => Ok(()),
    }
}

/// Rejects a signature that no method of a dyn-compatible trait can have, whatever its receiver,
/// in a message that names `attribute`.
///
/// Postcondition: `Ok` exactly when `signature` has no type or const parameter, and no
/// `impl Trait` in an argument or its return type, at any depth; an `async fn` passes.
pub fn check_dyn_signature(signature: &Signature, attribute: &str) -> syn::Result<()> {
    if let Some(param) = signature
        .generics
        .params
        .iter()
        .find(|param| !matches!(param, GenericParam::Lifetime(_)))
    {
        return Err(Error::new_spanned(
            param,
            format!(
                "{attribute} cannot serve a method with type or const parameters, which a \
                 dyn-compatible method cannot have"
            ),
        ));
    }

    reject_impl_trait_arguments(signature, attribute)?;
    reject_impl_trait_return(&signature.output, attribute)
}

/// Rejects an associated item that no dyn-compatible trait can have, in a message that names
/// `attribute`.
///
/// Postcondition: `Ok` exactly when `item` is neither an associated const nor a generic associated
/// type.
pub fn check_dyn_assoc_item(item: &TraitItem, attribute: &str) -> syn::Result<()> {
    match item {
        TraitItem::Const(item) => Err(Error::new_spanned(
            item,
            format!(
                "{attribute} cannot serve a trait with an associated const, which a \
                 dyn-compatible trait cannot have"
            ),
        )),
        TraitItem::Type(item) if !item.generics.params.is_empty() => Err(Error::new_spanned(
            item,
            format!(
                "{attribute} cannot serve a trait with a generic associated type, which a \
                 dyn-compatible trait cannot have"
            ),
        )),
        _ => Ok(()),
    }
}

fn reject_impl_trait_arguments(signature: &Signature, attribute: &str) -> syn::Result<()> {
    for input in &signature.inputs {
        if let FnArg::Typed(argument) = input
            && let Some(impl_trait) = find_impl_trait(&argument.ty)
        {
            return Err(Error::new_spanned(
                impl_trait,
                format!(
                    "{attribute} cannot serve a method with an `impl Trait` argument, which is a \
                     type parameter that a dyn-compatible method cannot have"
                ),
            ));
        }
    }

    Ok(())
}

fn reject_impl_trait_return(output: &ReturnType, attribute: &str) -> syn::Result<()> {
    let ReturnType::Type(_, return_type) = output else {
        return Ok(());
    };

    let Some(impl_trait) = find_impl_trait(return_type) else {
        return Ok(());
    };

    let message = if names_future(impl_trait) {
        format!(
            "{attribute} cannot serve a method that returns `impl Future`; write an `async fn`, \
             with `#[async_trait::async_trait]` from the `async-trait` crate below \
             `#[cgp_component]`"
        )
    } else {
        format!(
            "{attribute} cannot serve a method that returns `impl Trait`, which a dyn-compatible \
             method cannot return"
        )
    };

    Err(Error::new_spanned(impl_trait, message))
}

/// Whether one of the bounds of `impl_trait` is a path ending in `Future`.
fn names_future(impl_trait: &TypeImplTrait) -> bool {
    impl_trait.bounds.iter().any(|bound| {
        matches!(bound, TypeParamBound::Trait(bound)
            if bound.path.segments.last().is_some_and(|segment| segment.ident == "Future"))
    })
}

/// The first `impl Trait` in `ty`, at any depth.
fn find_impl_trait(ty: &syn::Type) -> Option<&TypeImplTrait> {
    let mut finder = ImplTraitFinder { found: None };
    finder.visit_type(ty);
    finder.found
}

struct ImplTraitFinder<'ast> {
    found: Option<&'ast TypeImplTrait>,
}

impl<'ast> Visit<'ast> for ImplTraitFinder<'ast> {
    fn visit_type_impl_trait(&mut self, impl_trait: &'ast TypeImplTrait) {
        if self.found.is_none() {
            self.found = Some(impl_trait);
        }

        visit::visit_type_impl_trait(self, impl_trait);
    }
}
