use core::mem;

use syn::parse::Parse;
use syn::punctuated::Punctuated;
use syn::token::Comma;
use syn::{Attribute, ItemTrait, Meta, TypeParamBound};

use crate::types::attributes::{
    DeriveDelegateAttribute, DeriveDelegateAttributes, DeriveDispatchAttribute, DeriveDynAttribute,
    DeriveDynDispatchAttribute, PrefixAttribute, UseTypeAttribute, UseTypeAttributes,
    extract_dispatch, reject_stray_dispatch_markers,
};
use crate::types::dispatch::{DispatchMacro, DispatchRecords, DynDispatchSpec};

/// A component's trait without its CGP attributes, and what those attributes and the `#[dispatch]`
/// markers say.
pub struct PreprocessedTrait {
    /// The trait's modifier attributes.
    pub attributes: CgpComponentAttributes,
    /// What each method dispatches on, which is `Some` exactly when the trait has
    /// `#[derive_dispatch]`.
    pub dispatch_records: Option<DispatchRecords>,
    /// Which argument of each method can be a trait object, which is `Some` exactly when the trait
    /// has `#[derive_dyn_dispatch]`.
    pub dyn_dispatch: Option<DynDispatchSpec>,
    /// The trait with the attributes applied and without the markers.
    pub item_trait: ItemTrait,
}

/// The modifier attributes a `#[cgp_component]` trait carries.
#[derive(Default, Clone)]
pub struct CgpComponentAttributes {
    /// The `#[extend]` supertraits.
    pub extend: Vec<TypeParamBound>,
    /// The `#[use_type]` imports.
    pub use_type: UseTypeAttributes,
    /// The `#[prefix]` registrations.
    pub prefixes: Vec<PrefixAttribute>,
    /// The `#[derive_delegate]` tables.
    pub derive_delegate_attributes: DeriveDelegateAttributes,
    /// The `#[derive_dyn]` attribute, which may appear once.
    pub derive_dyn: Option<DeriveDynAttribute>,
    /// The `#[derive_dispatch]` attribute, which may appear once.
    pub derive_dispatch: Option<DeriveDispatchAttribute>,
    /// The `#[derive_dyn_dispatch]` attribute, which may appear once.
    pub derive_dyn_dispatch: Option<DeriveDynDispatchAttribute>,
}

impl CgpComponentAttributes {
    /// Parses the attributes and applies them to the trait.
    pub fn preprocess(item_trait: &ItemTrait) -> syn::Result<PreprocessedTrait> {
        let mut item_trait = item_trait.clone();

        let attributes = Self::parse(&mut item_trait.attrs)?;

        // Both attributes read the markers, and one pass records them. With both, its messages name
        // `#[derive_dispatch]`, which accepts more forms, and `DynDispatchSpec` refuses the rest.
        let dispatch_macro = match (&attributes.derive_dispatch, &attributes.derive_dyn_dispatch) {
            (Some(DeriveDispatchAttribute), _) => Some(DispatchMacro::DeriveDispatch),
            (None, Some(_)) => Some(DispatchMacro::DeriveDynDispatch),
            (None, None) => None,
        };

        // The dispatch step removes the markers before any other step reads the trait, and
        // before `#[use_type]` rewrites it, so each error points at the source the user wrote.
        let records = match dispatch_macro {
            Some(macro_) => {
                let imported_types: Vec<_> = attributes
                    .use_type
                    .attributes
                    .iter()
                    .flat_map(|spec| spec.type_idents.iter())
                    // The provider trait's projection names the associated type by its own name,
                    // whatever alias the trait writes it as, so the step records that name.
                    .map(|type_ident| type_ident.type_ident.clone())
                    .collect();

                let (stripped, records) = extract_dispatch(&item_trait, &imported_types, macro_)?;
                item_trait = stripped;
                Some(records)
            }
            None => {
                reject_stray_dispatch_markers(&item_trait)?;
                None
            }
        };

        let dyn_dispatch = records
            .as_ref()
            .filter(|_| attributes.derive_dyn_dispatch.is_some())
            .map(|records| DynDispatchSpec::parse(&item_trait, records))
            .transpose()?;

        let dispatch_records = records.filter(|_| attributes.derive_dispatch.is_some());

        item_trait.supertraits.extend(attributes.extend.clone());

        attributes.use_type.transform_item_trait(&mut item_trait)?;

        Ok(PreprocessedTrait {
            attributes,
            dispatch_records,
            dyn_dispatch,
            item_trait,
        })
    }

    /// Parses the trait's modifier attributes.
    pub fn parse(attributes: &mut Vec<Attribute>) -> syn::Result<Self> {
        let mut parsed_attributes = CgpComponentAttributes::default();

        let in_attributes = mem::take(attributes);

        for attribute in in_attributes.into_iter() {
            if let Some(ident) = attribute.path().get_ident() {
                if ident == "extend" {
                    let extend_bound = attribute
                        .parse_args_with(Punctuated::<TypeParamBound, Comma>::parse_terminated)?;
                    parsed_attributes.extend.extend(extend_bound);
                } else if ident == "use_type" {
                    let use_type_specs = attribute
                        .parse_args_with(Punctuated::<UseTypeAttribute, Comma>::parse_terminated)?;

                    for use_type_spec in use_type_specs.iter() {
                        for type_ident in use_type_spec.type_idents.iter() {
                            if type_ident.open {
                                return Err(syn::Error::new_spanned(
                                    &type_ident.type_ident,
                                    "Open imports cannot be used in component trait definition",
                                ));
                            }

                            if let Some(equals) = &type_ident.equals {
                                return Err(syn::Error::new_spanned(
                                    equals,
                                    "Type equality constraints cannot be used in component trait definition",
                                ));
                            }
                        }
                    }

                    parsed_attributes.use_type.attributes.extend(use_type_specs);
                } else if ident == "prefix" {
                    let namespace_specs = attribute.parse_args_with(PrefixAttribute::parse)?;
                    parsed_attributes.prefixes.push(namespace_specs);
                } else if ident == "uses" {
                    // `#[uses]` imports a provider's dependencies; on a trait definition it would
                    // only be left for the compiler, which knows no such attribute.
                    let bounds = &attribute.meta.require_list()?.tokens;
                    return Err(syn::Error::new_spanned(
                        &attribute,
                        format!(
                            "`#[uses]` declares the dependencies of a provider, not of a trait; write `#[extend({bounds})]` to make it a supertrait"
                        ),
                    ));
                } else if ident == "handle_error" {
                    // `#[handle_error]` rewrites a body, and a trait definition has none to
                    // rewrite; left in place, the compiler would report an unknown attribute.
                    return Err(syn::Error::new_spanned(
                        &attribute,
                        "`#[handle_error]` rewrites the body of a `#[cgp_fn]` function, a `#[cgp_impl]` provider, or a `#[cgp_module]` module, not a trait definition",
                    ));
                } else if ident == "handle_log" {
                    // `#[handle_log]` rewrites a body too, which a trait definition lacks.
                    return Err(syn::Error::new_spanned(
                        &attribute,
                        "`#[handle_log]` rewrites the body of a `#[cgp_fn]` function, a `#[cgp_impl]` provider, or a `#[cgp_module]` module, not a trait definition",
                    ));
                } else if ident == "derive_delegate" {
                    let derive_delegate_attribute =
                        attribute.parse_args_with(DeriveDelegateAttribute::parse)?;
                    parsed_attributes
                        .derive_delegate_attributes
                        .attributes
                        .push(derive_delegate_attribute);
                } else if ident == "derive_dyn" {
                    if parsed_attributes.derive_dyn.is_some() {
                        return Err(syn::Error::new_spanned(
                            &attribute,
                            "`#[derive_dyn]` may appear once on a component",
                        ));
                    }

                    let derive_dyn = match &attribute.meta {
                        Meta::Path(_) => DeriveDynAttribute::default(),
                        _ => attribute.parse_args_with(DeriveDynAttribute::parse)?,
                    };

                    parsed_attributes.derive_dyn = Some(derive_dyn);
                } else if ident == "derive_dyn_dispatch" {
                    if parsed_attributes.derive_dyn_dispatch.is_some() {
                        return Err(syn::Error::new_spanned(
                            &attribute,
                            "`#[derive_dyn_dispatch]` may appear once on a component",
                        ));
                    }

                    let derive_dyn_dispatch = match &attribute.meta {
                        Meta::Path(_) => DeriveDynDispatchAttribute::default(),
                        _ => attribute.parse_args_with(DeriveDynDispatchAttribute::parse)?,
                    };

                    parsed_attributes.derive_dyn_dispatch = Some(derive_dyn_dispatch);
                } else if ident == "derive_dispatch" {
                    if parsed_attributes.derive_dispatch.is_some() {
                        return Err(syn::Error::new_spanned(
                            &attribute,
                            "`#[derive_dispatch]` may appear once on a component",
                        ));
                    }

                    parsed_attributes.derive_dispatch =
                        Some(DeriveDispatchAttribute::parse_attribute(&attribute)?);
                } else {
                    attributes.push(attribute);
                }
            } else {
                attributes.push(attribute);
            }
        }

        Ok(parsed_attributes)
    }
}
