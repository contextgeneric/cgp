use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit_mut::VisitMut;
use syn::{
    Error, Expr, FnArg, GenericArgument, GenericParam, Ident, Item, ItemImpl, ItemTrait, Pat,
    PathArguments, ReturnType, Signature, TraitItemFn, Type, TypeParamBound, WherePredicate,
};

use super::lifetime::*;
use super::projections::*;
use super::shape::*;
use crate::exports::{
    Either, ExtractField, Field, FinalizeExtract, HasExtractor, HasExtractorMut, HasExtractorRef,
    HasFields, Void,
};
use crate::functions::parse_internal;
use crate::types::dispatch::{DispatchForm, DispatchMethodRecord, DispatchPosition};

impl DispatchForm {
    pub(super) fn extractor_trait(&self) -> Type {
        match self {
            DispatchForm::Owned => syn::parse_quote!(#HasExtractor),
            DispatchForm::Ref(_) => syn::parse_quote!(#HasExtractorRef),
            DispatchForm::Mut(_) => syn::parse_quote!(#HasExtractorMut),
        }
    }

    pub(super) fn is_borrowed(&self) -> bool {
        !matches!(self, DispatchForm::Owned)
    }
}

/// One method's walk: its trait name, its signature with the marked argument's place taken by
/// the extractor, and how it returns.
pub(super) struct MethodWalk {
    pub(super) walk_ident: Ident,
    pub(super) method_ident: Ident,
    pub(super) form: DispatchForm,
    /// The index of the marked argument among the provider method's inputs.
    pub(super) marked_index: usize,
    /// The provider method's signature, with each argument renamed by position and the trait's
    /// own associated types replaced by their parameters.
    pub(super) signature: Signature,
    /// The provider method's own signature, with each argument renamed by position, for the
    /// `UseDispatch` impl.
    pub(super) impl_signature: Signature,
    /// The method's output: `Some(ty)` for an `async fn` or a method that returns
    /// `impl Future<Output = ty>`, whose walk returns a future.
    pub(super) future_output: Option<Type>,
    /// The lifetime of a marked borrow that names a lifetime the method does not declare, such
    /// as a trait's `'a` in `&'a self` or `'static`, which the walk takes as it is instead of
    /// quantifying `'__a__`.
    pub(super) fixed_lifetime: Option<syn::Lifetime>,
    /// The provider method's `#[track_caller]`, if any, which the walk method takes so that a
    /// caller's location passes through the walk to the payload's provider.
    pub(super) track_caller: Vec<syn::Attribute>,
    /// Whether a quantified walk drops its `'__a__` parameter, as for an asynchronous method whose
    /// walk signature names `'__a__` only in the marked argument. The walk's `Either` impl then
    /// reads the payload through `Borrow` or `BorrowMut`. rustc proves the dispatched future
    /// `Send` for a borrowed input only without the parameter (rust-lang/rust#100013).
    pub(super) lifetime_free: bool,
}

impl MethodWalk {
    pub(super) fn new(
        shape: &TraitShape,
        record: &DispatchMethodRecord,
        provider_method: &TraitItemFn,
        has_receiver: bool,
    ) -> syn::Result<Self> {
        // The receiver is the provider method's first argument, the context.
        let marked_index = match record.position {
            DispatchPosition::Argument(position) => position + usize::from(has_receiver),
            DispatchPosition::Receiver if has_receiver => 0,
            DispatchPosition::Receiver => {
                return Err(Error::new_spanned(
                    &record.ident,
                    "receiver dispatch needs a receiver",
                ));
            }
        };
        let mut impl_signature = provider_method.sig.clone();

        for (index, input) in impl_signature.inputs.iter_mut().enumerate() {
            if let FnArg::Typed(argument) = input {
                let ident = positional_ident(index);
                *argument.pat = Pat::Ident(syn::PatIdent {
                    attrs: Vec::new(),
                    by_ref: None,
                    mutability: None,
                    ident,
                    subpat: None,
                });
            }
        }

        let mut signature = impl_signature.clone();
        let mut replacer = ReplaceSelfAssocTypes {
            assoc_types: &shape.assoc_types,
        };
        replacer.visit_signature_mut(&mut signature);

        ReplaceProjections {
            projections: &shape.projections,
        }
        .visit_signature_mut(&mut signature);

        let fixed_lifetime = fixed_lifetime(&provider_method.sig, &record.form);
        let walk_lifetime = fixed_lifetime
            .clone()
            .unwrap_or_else(|| syn::parse_quote!('__a__));

        // A named lifetime that is not fixed is the method's own, which the walk replaces.
        let method_lifetime = match (&record.form, &fixed_lifetime) {
            (DispatchForm::Ref(Some(lifetime)) | DispatchForm::Mut(Some(lifetime)), None) => {
                Some(lifetime)
            }
            _ => None,
        };

        tie_walk_lifetime(
            &mut signature,
            method_lifetime,
            &record.form,
            &record.position,
            &walk_lifetime,
        );

        let future_output = future_output(&signature);
        let lifetime_free = future_output.is_some()
            && record.form.is_borrowed()
            && fixed_lifetime.is_none()
            && !names_lifetime_outside(&signature, marked_index, &walk_lifetime);

        let track_caller = provider_method
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("track_caller"))
            .cloned()
            .collect();

        Ok(Self {
            walk_ident: format_ident!("__{}__method__{}", shape.provider_ident, record.ident),
            method_ident: record.ident.clone(),
            form: record.form.clone(),
            marked_index,
            signature,
            impl_signature,
            future_output,
            fixed_lifetime,
            track_caller,
            lifetime_free,
        })
    }

    /// Whether the walk trait takes `'__a__` as a parameter.
    pub(super) fn has_lifetime_param(&self) -> bool {
        self.is_quantified() && !self.lifetime_free
    }

    /// Whether the walk quantifies its own `'__a__`: a borrowed form without a fixed lifetime.
    pub(super) fn is_quantified(&self) -> bool {
        self.form.is_borrowed() && self.fixed_lifetime.is_none()
    }

    /// The lifetime of the marked borrow in the walk: the fixed one, or `'__a__`.
    pub(super) fn walk_lifetime(&self) -> syn::Lifetime {
        self.fixed_lifetime
            .clone()
            .unwrap_or_else(|| syn::parse_quote!('__a__))
    }

    /// The walk trait's own parameters: `'__a__` for a borrowed form, the provider trait's other
    /// parameters, `__Inner__`, `__Extractor__`, and the associated-type and imported-type
    /// parameters.
    pub(super) fn trait_params(&self, shape: &TraitShape) -> Vec<GenericParam> {
        let mut params: Vec<GenericParam> = Vec::new();

        if self.has_lifetime_param() {
            params.push(syn::parse_quote!('__a__));
        }

        params.extend(shape.other_params.iter().cloned());
        params.push(syn::parse_quote!(__Inner__));
        params.push(syn::parse_quote!(__Extractor__));

        for param in shape.assoc_params() {
            params.push(syn::parse_quote!(#param));
        }

        for projection in &shape.projections {
            let param = &projection.param;
            params.push(syn::parse_quote!(#param));
        }

        params
    }

    /// The walk trait's arguments, with `extractor` in the `__Extractor__` position, and each
    /// imported type as its walk parameter, or as its projection on the context for the
    /// `UseDispatch` impl when `projected` is set.
    pub(super) fn trait_args(
        &self,
        shape: &TraitShape,
        extractor: &Type,
        projected: bool,
    ) -> Vec<GenericArgument> {
        let mut args: Vec<GenericArgument> = Vec::new();

        if self.has_lifetime_param() {
            args.push(syn::parse_quote!('__a__));
        }

        args.extend(shape.other_args.iter().cloned());
        args.push(syn::parse_quote!(__Inner__));
        args.push(GenericArgument::Type(extractor.clone()));

        for param in shape.assoc_params() {
            args.push(syn::parse_quote!(#param));
        }

        for projection in &shape.projections {
            let arg = if projected {
                projection.ty.clone()
            } else {
                let param = &projection.param;
                syn::parse_quote!(#param)
            };
            args.push(GenericArgument::Type(arg));
        }

        args
    }

    /// The walk method's signature: `dispatch`, with the extractor in the marked argument's
    /// place, no `async`, and a future as its output when the method is asynchronous.
    pub(super) fn walk_signature(&self) -> syn::Result<Signature> {
        let mut signature = self.signature.clone();
        signature.ident = Ident::new("dispatch", Span::call_site());
        signature.asyncness = None;

        let marked = positional_ident(self.marked_index);
        let marked_input = signature
            .inputs
            .iter_mut()
            .nth(self.marked_index)
            .ok_or_else(|| Error::new_spanned(&self.method_ident, "no marked argument"))?;
        *marked_input = parse_internal!(#marked: __Extractor__);

        if let Some(output) = &self.future_output {
            signature.output = parse_internal!(-> impl ::core::future::Future<Output = #output>);
        }

        Ok(signature)
    }

    /// The arguments that pass the walk's inputs on, with `marked` in the marked position.
    pub(super) fn call_args(&self, marked: Expr) -> Punctuated<Expr, Comma> {
        self.signature
            .inputs
            .iter()
            .enumerate()
            .map(|(index, _)| {
                if index == self.marked_index {
                    marked.clone()
                } else {
                    let ident = positional_ident(index);
                    syn::parse_quote!(#ident)
                }
            })
            .collect()
    }

    pub(super) fn await_suffix(&self) -> proc_macro2::TokenStream {
        if self.future_output.is_some() {
            quote!(.await)
        } else {
            quote!()
        }
    }

    /// The body that wraps `expr` in `async move` for an asynchronous method.
    pub(super) fn wrap_body(&self, expr: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        if self.future_output.is_some() {
            quote!({ async move { #expr } })
        } else {
            quote!({ #expr })
        }
    }

    /// The walk trait with its `Either` and `Void` impls.
    pub(super) fn to_items(&self, shape: &TraitShape) -> syn::Result<Vec<Item>> {
        let walk_ident = &self.walk_ident;
        let vis = &shape.vis;
        let trait_params = self.trait_params(shape);
        let other_predicates = &shape.other_predicates;
        let walk_signature = self.walk_signature()?;
        let track_caller = &self.track_caller;

        let walk_trait: ItemTrait = parse_internal! {
            #[doc(hidden)]
            #[allow(non_camel_case_types)]
            #vis trait #walk_ident < #(#trait_params),* >
            where
                #(#other_predicates,)*
            {
                #(#track_caller)*
                #walk_signature;
            }
        };

        let marked = positional_ident(self.marked_index);
        let method_ident = &self.method_ident;
        let await_suffix = self.await_suffix();

        let remainder: Type = parse_internal!(<__Extractor__ as #ExtractField<__Tag__>>::Remainder);
        let rest_args_generic = self.trait_args(shape, &remainder, false);
        let inner_value: Expr = match (&self.form, self.lifetime_free) {
            (DispatchForm::Ref(_), true) => {
                parse_internal!(::core::borrow::Borrow::<__Value__>::borrow(&__value__))
            }
            (DispatchForm::Mut(_), true) => {
                parse_internal!(::core::borrow::BorrowMut::<__Value__>::borrow_mut(
                    &mut __value__
                ))
            }
            _ => parse_internal!(__value__),
        };
        let inner_args = self.call_args(inner_value);
        let rest_args = self.call_args(parse_internal!(__remainder__));
        let provider_ident = &shape.provider_ident;
        let inner_provider_args = shape.provider_args(&parse_internal!(__Value__));

        let value_binding = if matches!(self.form, DispatchForm::Mut(_)) && self.lifetime_free {
            quote!(mut __value__)
        } else {
            quote!(__value__)
        };

        let either_body = self.wrap_body(quote! {
            match #ExtractField::extract_field(#marked, ::core::marker::PhantomData::<__Tag__>) {
                ::core::result::Result::Ok(#value_binding) =>
                    <__Inner__ as #provider_ident < #(#inner_provider_args),* >>::#method_ident(
                        #inner_args
                    ) #await_suffix,
                ::core::result::Result::Err(__remainder__) =>
                    <__Rest__ as #walk_ident < #(#rest_args_generic),* >>::dispatch(#rest_args)
                        #await_suffix,
            }
        });

        let walk_lifetime = self.walk_lifetime();

        let value_type: Type = match &self.form {
            DispatchForm::Owned => parse_internal!(__Value__),
            DispatchForm::Ref(_) => parse_internal!(&#walk_lifetime __Value__),
            DispatchForm::Mut(_) => parse_internal!(&#walk_lifetime mut __Value__),
        };

        let lifetime_bound: Vec<WherePredicate> = if self.form.is_borrowed() && !self.lifetime_free
        {
            vec![parse_internal!(__Value__: #walk_lifetime)]
        } else {
            Vec::new()
        };

        let extracted: Type = parse_internal!(<__Extractor__ as #ExtractField<__Tag__>>::Value);
        let extractor_bound: Vec<WherePredicate> = match (&self.form, self.lifetime_free) {
            (DispatchForm::Ref(_), true) => vec![
                parse_internal!(__Extractor__: #ExtractField<__Tag__>),
                parse_internal!(#extracted: ::core::borrow::Borrow<__Value__>),
            ],
            (DispatchForm::Mut(_), true) => vec![
                parse_internal!(__Extractor__: #ExtractField<__Tag__>),
                parse_internal!(#extracted: ::core::borrow::BorrowMut<__Value__>),
            ],
            _ => vec![parse_internal!(
                __Extractor__: #ExtractField<__Tag__, Value = #value_type>
            )],
        };

        let value_predicates = shape.value_predicates();
        let inner_bound = shape.inner_bound(true)?;
        let self_args = self.trait_args(shape, &parse_internal!(__Extractor__), false);
        let projection_predicates = shape.projection_predicates();

        let mut either_impl_params = self.trait_params(shape);
        either_impl_params.push(parse_internal!(__Tag__));
        either_impl_params.push(parse_internal!(__Value__));
        either_impl_params.push(parse_internal!(__Rest__));

        let either_impl: ItemImpl = parse_internal! {
            impl < #(#either_impl_params),* > #walk_ident < #(#self_args),* >
                for #Either < #Field < __Tag__, __Value__ >, __Rest__ >
            where
                #(#other_predicates,)*
                #(#value_predicates,)*
                #(#lifetime_bound,)*
                #(#projection_predicates,)*
                #(#extractor_bound,)*
                #inner_bound,
                __Rest__: #walk_ident < #(#rest_args_generic),* >,
            {
                #walk_signature #either_body
            }
        };

        let void_signature = unused_inputs(&walk_signature, self.marked_index);
        let void_body = self.wrap_body(quote!(#FinalizeExtract::finalize_extract(#marked)));

        let void_impl: ItemImpl = parse_internal! {
            impl < #(#trait_params),* > #walk_ident < #(#self_args),* > for #Void
            where
                #(#other_predicates,)*
                __Extractor__: #FinalizeExtract,
            {
                #void_signature #void_body
            }
        };

        Ok(vec![
            Item::Trait(walk_trait),
            Item::Impl(either_impl),
            Item::Impl(void_impl),
        ])
    }

    /// The bounds on `P::Fields` that the `UseDispatch` impl needs for this walk: `for<'__a__>`
    /// over the extractor for a quantified walk, or, for a fixed lifetime `'l`, the bound at
    /// `'l` with `P: 'l`, which the extractor's type requires.
    pub(super) fn to_use_dispatch_predicates(
        &self,
        shape: &TraitShape,
    ) -> syn::Result<Vec<WherePredicate>> {
        let param = &shape.param;
        let walk_ident = &self.walk_ident;
        let walk_lifetime = self.walk_lifetime();

        let extractor: Type = match &self.form {
            DispatchForm::Owned => parse_internal!(<#param as #HasExtractor>::Extractor),
            DispatchForm::Ref(_) => {
                parse_internal!(<#param as #HasExtractorRef>::ExtractorRef<#walk_lifetime>)
            }
            DispatchForm::Mut(_) => {
                parse_internal!(<#param as #HasExtractorMut>::ExtractorMut<#walk_lifetime>)
            }
        };

        let args = self.trait_args(shape, &extractor, true);

        if self.is_quantified() {
            Ok(vec![parse_internal! {
                for<'__a__> <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
            }])
        } else if self.form.is_borrowed() {
            Ok(vec![
                parse_internal!(#param: #walk_lifetime),
                parse_internal! {
                    <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
                },
            ])
        } else {
            Ok(vec![parse_internal! {
                <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
            }])
        }
    }

    /// The `UseDispatch` impl's method, which calls the walk with the marked argument's
    /// extractor.
    pub(super) fn to_use_dispatch_method(
        &self,
        shape: &TraitShape,
    ) -> syn::Result<syn::ImplItemFn> {
        let param = &shape.param;
        let walk_ident = &self.walk_ident;
        let marked = positional_ident(self.marked_index);

        let extractor_expr: Expr = match &self.form {
            DispatchForm::Owned => parse_internal!(#HasExtractor::to_extractor(#marked)),
            DispatchForm::Ref(_) => parse_internal!(#HasExtractorRef::extractor_ref(#marked)),
            DispatchForm::Mut(_) => parse_internal!(#HasExtractorMut::extractor_mut(#marked)),
        };

        let infer: Type = parse_internal!(_);
        let mut args = self.trait_args(shape, &infer, true);

        if self.has_lifetime_param() {
            args[0] = parse_internal!('_);
        }

        let call_args = self.call_args(extractor_expr);
        let call = quote! {
            < <#param as #HasFields>::Fields as #walk_ident < #(#args),* > >::dispatch(#call_args)
        };

        let mut sig = self.impl_signature.clone();
        crate::functions::strip_parameter_mutability(&mut sig);

        let block: syn::Block = if sig.asyncness.is_some() {
            parse_internal!({ #call.await })
        } else {
            parse_internal!({ #call })
        };

        Ok(syn::ImplItemFn {
            attrs: Vec::new(),
            vis: syn::Visibility::Inherited,
            defaultness: None,
            sig,
            block,
        })
    }
}

pub(super) fn positional_ident(index: usize) -> Ident {
    format_ident!("__arg_{}__", index)
}

/// The signature with every input but the extractor at `marked_index` bound to `_`.
pub(super) fn unused_inputs(signature: &Signature, marked_index: usize) -> Signature {
    let mut signature = signature.clone();

    for (index, input) in signature.inputs.iter_mut().enumerate() {
        if index != marked_index
            && let FnArg::Typed(argument) = input
        {
            *argument.pat = Pat::Wild(syn::PatWild {
                attrs: Vec::new(),
                underscore_token: Default::default(),
            });
        }
    }

    signature
}

/// The output of an asynchronous method: its declared output for an `async fn`, or `X` for a
/// method that returns `impl Future<Output = X>`; `None` for any other method.
pub(super) fn future_output(signature: &Signature) -> Option<Type> {
    let declared: Type = match &signature.output {
        ReturnType::Default => syn::parse_quote!(()),
        ReturnType::Type(_, ty) => (**ty).clone(),
    };

    if signature.asyncness.is_some() {
        return Some(declared);
    }

    let Type::ImplTrait(impl_trait) = &declared else {
        return None;
    };

    impl_trait.bounds.iter().find_map(|bound| {
        let TypeParamBound::Trait(trait_bound) = bound else {
            return None;
        };
        let segment = trait_bound.path.segments.last()?;
        if segment.ident != "Future" {
            return None;
        }
        let PathArguments::AngleBracketed(arguments) = &segment.arguments else {
            return None;
        };
        arguments.args.iter().find_map(|argument| match argument {
            GenericArgument::AssocType(assoc) if assoc.ident == "Output" => Some(assoc.ty.clone()),
            _ => None,
        })
    })
}
