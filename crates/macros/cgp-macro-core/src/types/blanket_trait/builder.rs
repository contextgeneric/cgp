use syn::punctuated::Punctuated;
use syn::token::Plus;
use syn::{
    Attribute, Block, FnArg, Generics, Ident, ImplItemFn, ImplItemType, ItemImpl, ItemTrait, Pat,
    PatWild, Signature, TraitItemFn, TraitItemType, Type, TypeParamBound, Visibility,
    WherePredicate,
};

use crate::functions::parse_internal;
use crate::traits::AddTypeParamBounds;
use crate::types::attributes::FunctionAttributes;
use crate::types::implicits::ImplicitArgFields;

/// One trait and its blanket impl over `__Context__`, built from lowered methods and
/// associated types.
///
/// The impl's `where` clause takes, in order: the `#[extend]` and `#[uses]` bounds, the
/// `#[extend_where]` predicates, the error bounds, the log bounds, the implicit arguments'
/// bounds, the `#[use_type]` and `#[use_provider]` predicates, and the extra predicates.
pub struct BlanketTraitBuilder<'a> {
    /// The trait's name.
    pub ident: &'a Ident,
    /// The trait's visibility.
    pub vis: &'a Visibility,
    /// The trait's own generics, which the impl repeats after `__Context__`.
    pub generics: &'a Generics,
    /// The companion attributes, which add supertraits, bounds, and imports.
    pub attributes: &'a FunctionAttributes,
    /// The attributes on the trait, after its generated items.
    pub trait_attrs: Vec<Attribute>,
    /// The attributes on the impl.
    pub impl_attrs: Vec<Attribute>,
    /// Supertraits added before the `#[extend]` ones.
    pub supertraits: Vec<TypeParamBound>,
    /// The methods, in order.
    pub methods: Vec<LoweredMethod>,
    /// The associated types, declared before the methods.
    pub assoc_types: Vec<AssocType>,
    /// The `Self` bounds `#[handle_error]` needs, joined into one predicate.
    pub error_bounds: &'a [TypeParamBound],
    /// The `Self` bounds `#[handle_log]` needs, joined into one predicate.
    pub log_bounds: &'a [TypeParamBound],
    /// The `#[implicit]` arguments, whose `HasField` bounds join the impl.
    pub implicit_args: &'a ImplicitArgFields,
    /// Predicates added last to the impl.
    pub extra_predicates: Vec<WherePredicate>,
}

/// A function lowered to a trait method and its impl.
#[derive(Clone)]
pub struct LoweredMethod {
    /// The attributes on the trait's method.
    pub trait_attrs: Vec<Attribute>,
    /// The attributes on the impl's method.
    pub impl_attrs: Vec<Attribute>,
    /// The signature, with the method's own generics.
    pub sig: Signature,
    /// The body.
    pub block: Block,
}

/// An associated type and its value on the impl.
#[derive(Clone)]
pub struct AssocType {
    /// The attributes on the trait's type and on the impl's value.
    pub attrs: Vec<Attribute>,
    /// The type's name.
    pub ident: Ident,
    /// The type's own generics.
    pub generics: Generics,
    /// The type's bounds on the trait.
    pub bounds: Punctuated<TypeParamBound, Plus>,
    /// The type's value on the impl.
    pub value: Type,
}

impl LoweredMethod {
    /// The method as the trait declares it.
    ///
    /// Postcondition: the signature is `self.sig` with the argument patterns that Rust denies in a
    /// method without a body (`patterns_in_fns_without_body`, `E0642`) replaced, as
    /// [`strip_patterns`] gives; the impl's method keeps them.
    pub fn to_trait_item(&self) -> TraitItemFn {
        TraitItemFn {
            attrs: self.trait_attrs.clone(),
            sig: strip_patterns(&self.sig),
            default: None,
            semi_token: None,
        }
    }

    /// The method as the impl defines it.
    pub fn to_impl_item(&self) -> ImplItemFn {
        ImplItemFn {
            attrs: self.impl_attrs.clone(),
            vis: Visibility::Inherited,
            defaultness: None,
            sig: self.sig.clone(),
            block: self.block.clone(),
        }
    }
}

/// The signature as a method without a body may declare it.
///
/// Postcondition: equal to `sig`, with these changes:
/// - a by-value receiver loses its `mut`;
/// - an argument's identifier pattern loses its `mut`, `ref`, and `@` subpattern;
/// - every other argument pattern, such as `(a, b)`, becomes `_`.
///
/// `&mut self` and `&mut T` arguments keep their `mut`, which belongs to the type.
pub fn strip_patterns(sig: &Signature) -> Signature {
    let mut sig = sig.clone();

    for input in sig.inputs.iter_mut() {
        match input {
            FnArg::Receiver(receiver) if receiver.reference.is_none() => {
                receiver.mutability = None;
            }
            FnArg::Typed(arg) => match arg.pat.as_mut() {
                Pat::Ident(pat_ident) => {
                    pat_ident.mutability = None;
                    pat_ident.by_ref = None;
                    pat_ident.subpat = None;
                }
                Pat::Wild(_) => {}
                pattern => {
                    *pattern = Pat::Wild(PatWild {
                        attrs: Vec::new(),
                        underscore_token: Default::default(),
                    });
                }
            },
            FnArg::Receiver(_) => {}
        }
    }

    sig
}

impl AssocType {
    /// The type as the trait declares it.
    pub fn to_trait_item(&self) -> TraitItemType {
        let colon_token = (!self.bounds.is_empty()).then(Default::default);

        TraitItemType {
            attrs: self.attrs.clone(),
            type_token: Default::default(),
            ident: self.ident.clone(),
            generics: self.generics.clone(),
            colon_token,
            bounds: self.bounds.clone(),
            default: None,
            semi_token: Default::default(),
        }
    }

    /// The type's value on the impl.
    pub fn to_impl_item(&self) -> ImplItemType {
        ImplItemType {
            attrs: self.attrs.clone(),
            vis: Visibility::Inherited,
            defaultness: None,
            type_token: Default::default(),
            ident: self.ident.clone(),
            generics: self.generics.clone(),
            eq_token: Default::default(),
            ty: self.value.clone(),
            semi_token: Default::default(),
        }
    }
}

impl BlanketTraitBuilder<'_> {
    /// Generates the trait.
    pub fn to_item_trait(&self) -> syn::Result<ItemTrait> {
        let ident = self.ident;
        let attributes = self.attributes;
        let types = self.assoc_types.iter().map(AssocType::to_trait_item);
        let methods = self.methods.iter().map(LoweredMethod::to_trait_item);

        let mut item_trait: ItemTrait = parse_internal! {
            pub trait #ident {
                #(#types)*
                #(#methods)*
            }
        };

        item_trait.generics = self.generics.clone();
        item_trait.generics.where_clause = None;

        item_trait
            .supertraits
            .extend(self.supertraits.iter().cloned());
        item_trait.supertraits.extend(attributes.extend.clone());

        if !attributes.extend_where.is_empty() {
            item_trait
                .generics
                .make_where_clause()
                .predicates
                .extend(attributes.extend_where.clone());
        }

        attributes.use_type.transform_item_trait(&mut item_trait)?;

        item_trait.attrs.extend(self.trait_attrs.iter().cloned());
        item_trait.vis = self.vis.clone();

        Ok(item_trait)
    }

    /// Generates the blanket impl.
    pub fn to_item_impl(&self) -> syn::Result<ItemImpl> {
        let ident = self.ident;
        let attributes = self.attributes;
        let type_generics = self.generics.split_for_impl().1;
        let values = self.assoc_types.iter().map(AssocType::to_impl_item);
        let methods = self.methods.iter().map(LoweredMethod::to_impl_item);

        let self_type: Type = parse_internal!(Self);

        let mut item_impl: ItemImpl = parse_internal! {
            impl #ident #type_generics for __Context__ {
                #(#values)*
                #(#methods)*
            }
        };

        item_impl.generics = self.generics.clone();
        // Insert the context as the leading impl generic. Position 0 is safe with
        // a lifetime present because `syn::Generics::to_tokens` emits lifetimes
        // first. See cgp-knowledge-base/cgp/implementation/README.md, "Generic-parameter insertion
        // and lifetime ordering".
        item_impl
            .generics
            .params
            .insert(0, parse_internal!(__Context__));

        item_impl
            .generics
            .params
            .extend(attributes.impl_generics.clone());

        {
            let mut bounds: Punctuated<TypeParamBound, Plus> = Punctuated::default();
            bounds.extend(attributes.extend.clone());
            bounds.extend(attributes.uses.iter().cloned());

            if !bounds.is_empty() {
                item_impl
                    .generics
                    .make_where_clause()
                    .predicates
                    .push(parse_internal! {
                        Self: #bounds
                    });
            }
        }

        if !attributes.extend_where.is_empty() {
            item_impl
                .generics
                .make_where_clause()
                .predicates
                .extend(attributes.extend_where.clone());
        }

        for bounds in [self.error_bounds, self.log_bounds] {
            if !bounds.is_empty() {
                let bounds = Punctuated::<TypeParamBound, Plus>::from_iter(bounds.iter().cloned());
                item_impl
                    .generics
                    .make_where_clause()
                    .predicates
                    .push(parse_internal! { Self: #bounds });
            }
        }

        self.implicit_args
            .add_bounds(&self_type, &mut item_impl.generics)?;

        attributes.use_type.transform_item_impl(&mut item_impl)?;
        attributes
            .use_provider
            .add_type_param_bounds(&self_type, &mut item_impl.generics)?;

        if !self.extra_predicates.is_empty() {
            item_impl
                .generics
                .make_where_clause()
                .predicates
                .extend(self.extra_predicates.iter().cloned());
        }

        item_impl.attrs.extend(self.impl_attrs.iter().cloned());

        Ok(item_impl)
    }
}
