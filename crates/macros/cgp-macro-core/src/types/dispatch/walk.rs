use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::visit_mut::VisitMut;
use syn::{
    Error, Expr, FnArg, GenericArgument, GenericParam, Ident, Item, ItemImpl, ItemTrait, Pat,
    Signature, Type, WherePredicate,
};

use super::future::future_output;
use super::lifetime::*;
use super::projections::*;
use super::shape::*;
use crate::exports::{
    Either, ExtractField, Field, FinalizeExtract, HasExtractor, HasExtractorMut, HasExtractorRef,
    HasFields, Void,
};
use crate::functions::parse_internal;
use crate::names::walk_trait_ident;
use crate::types::dispatch::{DispatchEntryMethod, DispatchForm, DispatchMethodSpec};

impl DispatchForm {
    pub(super) fn extractor_trait(&self) -> Type {
        match self {
            DispatchForm::Owned => syn::parse_quote!(#HasExtractor),
            DispatchForm::Ref(_) => syn::parse_quote!(#HasExtractorRef),
            DispatchForm::Mut(_) => syn::parse_quote!(#HasExtractorMut),
        }
    }
}

/// One method's walk: its trait name, its signature with the marked argument's place taken by
/// the extractor, and how it returns.
pub(super) struct MethodWalk {
    pub(super) walk_ident: Ident,
    pub(super) method_ident: Ident,
    pub(super) form: DispatchForm,
    /// The index of the marked input among the method's inputs.
    pub(super) marked_index: usize,
    /// The method's signature, as the specification gives it, with each argument renamed by
    /// position and the trait's own associated types replaced by their parameters.
    pub(super) signature: Signature,
    /// The method's signature, as the specification gives it, with each argument renamed by
    /// position, for the impl that starts the walk.
    pub(super) impl_signature: Signature,
    /// The method's output: `Some(ty)` for an `async fn` or a method that returns
    /// `impl Future<Output = ty>`, whose walk returns a future.
    pub(super) future_output: Option<Type>,
    /// How the walk takes the marked borrow's lifetime.
    pub(super) lifetime: WalkLifetime,
    /// The method's `#[track_caller]`, if any, which the walk method takes so that a caller's
    /// location passes through the walk to what the payload calls.
    pub(super) track_caller: Vec<syn::Attribute>,
}

impl MethodWalk {
    pub(super) fn new(shape: &TraitShape, method: &DispatchMethodSpec) -> Self {
        let marked_index = method.marked_index();
        let mut impl_signature = method.signature().clone();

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
            trait_ident: &shape.trait_ident,
            assoc_types: &shape.assoc_types,
        };
        replacer.visit_signature_mut(&mut signature);

        ReplaceProjections {
            projections: &shape.projections,
        }
        .visit_signature_mut(&mut signature);

        let lifetime =
            classify_walk_lifetime(&signature, method.form(), method.position(), marked_index);

        if let Some(walk_lifetime) = lifetime.borrow_lifetime() {
            // A named lifetime that is not fixed is the method's own, which the walk replaces.
            let method_lifetime = match (method.form(), &lifetime) {
                (_, WalkLifetime::Fixed(_)) => None,
                (DispatchForm::Ref(lifetime) | DispatchForm::Mut(lifetime), _) => lifetime.as_ref(),
                (DispatchForm::Owned, _) => None,
            };

            tie_walk_lifetime(
                &mut signature,
                method_lifetime,
                method.form(),
                method.position(),
                &walk_lifetime,
            );
        }

        let future_output = future_output(&signature);

        Self {
            walk_ident: walk_trait_ident(&shape.trait_ident, method.ident()),
            method_ident: method.ident().clone(),
            form: method.form().clone(),
            marked_index,
            signature,
            impl_signature,
            future_output,
            lifetime,
            track_caller: method.track_caller().to_vec(),
        }
    }

    /// The lifetime of the marked borrow in the walk: the fixed one, or `'__a__`, which an owned
    /// form never reads.
    pub(super) fn walk_lifetime(&self) -> syn::Lifetime {
        self.lifetime
            .borrow_lifetime()
            .unwrap_or_else(|| syn::parse_quote!('__a__))
    }

    fn is_lifetime_free(&self) -> bool {
        self.lifetime == WalkLifetime::QuantifiedLifetimeFree
    }

    /// The walk trait's own parameters: `'__a__` when the walk takes it, the trait's other
    /// parameters, the callee's parameters, `__Extractor__`, and the associated-type and
    /// imported-type parameters.
    pub(super) fn trait_params(&self, shape: &TraitShape) -> Vec<GenericParam> {
        let mut params: Vec<GenericParam> = Vec::new();

        if self.lifetime.has_parameter() {
            params.push(syn::parse_quote!('__a__));
        }

        params.extend(shape.other_params.iter().cloned());
        params.extend(shape.callee.walk_params());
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
    /// imported type as its walk parameter, or as its projection on the context for the impl that
    /// starts the walk when `projected` is set.
    pub(super) fn trait_args(
        &self,
        shape: &TraitShape,
        extractor: &Type,
        projected: bool,
    ) -> Vec<GenericArgument> {
        let mut args: Vec<GenericArgument> = Vec::new();

        if self.lifetime.has_parameter() {
            args.push(syn::parse_quote!('__a__));
        }

        args.extend(shape.other_args.iter().cloned());
        args.extend(shape.callee.walk_args());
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

    /// The method's own type and const parameters as explicit arguments, as `::<T, N>`, or
    /// nothing when it has none. A call through the walk names them, since a parameter that no
    /// input names, such as `N` in `fn f<const N: usize>(&self) -> usize`, cannot be inferred.
    /// Lifetimes stay implicit, since a late-bound one cannot be named.
    pub(super) fn method_turbofish(&self) -> proc_macro2::TokenStream {
        let args: Vec<proc_macro2::TokenStream> = self
            .signature
            .generics
            .params
            .iter()
            .filter_map(|param| match param {
                GenericParam::Type(type_param) => {
                    let ident = &type_param.ident;
                    Some(quote!(#ident))
                }
                GenericParam::Const(const_param) => {
                    let ident = &const_param.ident;
                    Some(quote!(#ident))
                }
                GenericParam::Lifetime(_) => None,
            })
            .collect();

        if args.is_empty() {
            quote!()
        } else {
            quote!(::< #(#args),* >)
        }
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
        let inner_value: Expr = match (&self.form, self.is_lifetime_free()) {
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
        let inner_provider_args = shape.provider_args(&parse_internal!(__Value__));
        let callee_method =
            shape
                .callee
                .item_path(&shape.trait_ident, &inner_provider_args, method_ident);

        let value_binding = if matches!(self.form, DispatchForm::Mut(_)) && self.is_lifetime_free()
        {
            quote!(mut __value__)
        } else {
            quote!(__value__)
        };

        let turbofish = self.method_turbofish();

        let either_body = self.wrap_body(quote! {
            match #ExtractField::extract_field(#marked, ::core::marker::PhantomData::<__Tag__>) {
                ::core::result::Result::Ok(#value_binding) =>
                    #callee_method #turbofish (
                        #inner_args
                    ) #await_suffix,
                ::core::result::Result::Err(__remainder__) =>
                    <__Rest__ as #walk_ident < #(#rest_args_generic),* >>::dispatch #turbofish (#rest_args)
                        #await_suffix,
            }
        });

        let walk_lifetime = self.walk_lifetime();

        let value_type: Type = match &self.form {
            DispatchForm::Owned => parse_internal!(__Value__),
            DispatchForm::Ref(_) => parse_internal!(&#walk_lifetime __Value__),
            DispatchForm::Mut(_) => parse_internal!(&#walk_lifetime mut __Value__),
        };

        let lifetime_bound: Vec<WherePredicate> = if matches!(
            self.lifetime,
            WalkLifetime::Fixed(_) | WalkLifetime::Quantified
        ) {
            vec![parse_internal!(__Value__: #walk_lifetime)]
        } else {
            Vec::new()
        };

        let extracted: Type = parse_internal!(<__Extractor__ as #ExtractField<__Tag__>>::Value);
        let extractor_bound: Vec<WherePredicate> = match (&self.form, self.is_lifetime_free()) {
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
        let variant_bound = shape.callee.variant_bound(
            &shape.trait_ident,
            &inner_provider_args,
            &shape.assoc_types,
        );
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
                #variant_bound,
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

    /// The bounds on `P::Fields` that the impl that starts the walk needs: `for<'__a__>`
    /// over the extractor for a quantified walk, or, for a fixed lifetime `'l`, the bound at
    /// `'l` with `P: 'l`, which the extractor's type requires.
    pub(super) fn to_entry_predicates(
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

        if self.lifetime.is_quantified() {
            Ok(vec![parse_internal! {
                for<'__a__> <#param as #HasFields>::Fields: #walk_ident < #(#args),* >
            }])
        } else if let WalkLifetime::Fixed(_) = self.lifetime {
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

    /// The entry's method, which calls the walk with the marked input's extractor: from `self`
    /// when the signature keeps its receiver, as a plain trait's does, or from the marked
    /// argument.
    pub(super) fn to_entry_method(&self, shape: &TraitShape) -> syn::Result<DispatchEntryMethod> {
        let param = &shape.param;
        let walk_ident = &self.walk_ident;

        // A plain trait's method keeps its receiver, which no positional name rebinds.
        let marked: Expr = match self.impl_signature.inputs.iter().nth(self.marked_index) {
            Some(FnArg::Receiver(_)) => parse_internal!(self),
            _ => {
                let marked = positional_ident(self.marked_index);
                parse_internal!(#marked)
            }
        };

        let extractor_expr: Expr = match &self.form {
            DispatchForm::Owned => parse_internal!(#HasExtractor::to_extractor(#marked)),
            DispatchForm::Ref(_) => parse_internal!(#HasExtractorRef::extractor_ref(#marked)),
            DispatchForm::Mut(_) => parse_internal!(#HasExtractorMut::extractor_mut(#marked)),
        };

        let infer: Type = parse_internal!(_);
        let mut args = self.trait_args(shape, &infer, true);

        if self.lifetime.has_parameter() {
            args[0] = parse_internal!('_);
        }

        let call_args = self.call_args(extractor_expr);
        let turbofish = self.method_turbofish();
        let call = quote! {
            < <#param as #HasFields>::Fields as #walk_ident < #(#args),* > >::dispatch #turbofish (#call_args)
        };

        let mut sig = self.impl_signature.clone();
        crate::functions::strip_parameter_mutability(&mut sig);

        let block: syn::Block = if sig.asyncness.is_some() {
            parse_internal!({ #call.await })
        } else {
            parse_internal!({ #call })
        };

        Ok(DispatchEntryMethod {
            signature: sig,
            body: block,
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
