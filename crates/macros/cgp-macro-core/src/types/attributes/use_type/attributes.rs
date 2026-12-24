use quote::ToTokens;
use syn::visit_mut::VisitMut;
use syn::{Generics, ItemImpl, ItemTrait, Type, WherePredicate};

use crate::functions::parse_internal;
use crate::types::attributes::UseTypeAttribute;
use crate::types::attributes::use_type::grounding::ground_specs;
use crate::types::attributes::use_type::type_predicates::{
    derive_use_type_predicates, forbid_duplicate_aliases,
};
use crate::visitors::{OpenModuleTypes, ReplaceSelfTypeVisitor, SubstituteAbstractTypes};

/// The `#[use_type]` imports of a function or impl block.
#[derive(Default, Clone)]
pub struct UseTypeAttributes {
    /// The imports.
    pub attributes: Vec<UseTypeAttribute>,
}

impl UseTypeAttributes {
    /// Validate the import list and resolve every spec into fully-qualified form,
    /// the two steps that must precede any substitution.
    ///
    /// Aliases are checked for uniqueness first, because [`ground_specs`] resolves a
    /// reference through the spec that owns the alias and so needs one owner per
    /// name; it then grounds each spec against its dependencies and rejects a cycle.
    fn resolved_specs(&self) -> syn::Result<Vec<UseTypeAttribute>> {
        forbid_duplicate_aliases(&self.attributes)?;

        ground_specs(&self.attributes)
    }

    /// The imports, validated and grounded as `resolved_specs` gives them, with each `Self`
    /// in their context types replaced by `context`.
    ///
    /// `#[cgp_module]`'s context aliases project the abstract types on their own `Context`
    /// parameter rather than on `Self`, as in `<Context as HasCurrencyType>::Currency`.
    pub fn resolved_specs_for(&self, context: &Type) -> syn::Result<Vec<UseTypeAttribute>> {
        let mut grounded = self.resolved_specs()?;
        let no_skipped_items = Vec::new();

        for spec in grounded.iter_mut() {
            let mut visitor = ReplaceSelfTypeVisitor {
                replaced_type: context,
                skip_assoc_items: &no_skipped_items,
            };
            for ty in spec.groundable_types_mut() {
                visitor.visit_type_mut(ty);
            }
        }

        Ok(grounded)
    }

    /// Adds predicates to an impl's `where` clause, with the imports in them substituted.
    ///
    /// Use it for predicates that join the impl after `transform_item_impl`, which rewrites only
    /// those that the impl already has.
    ///
    /// Postcondition: `generics` ends with `predicates`, in order. Each bare alias in them, at any
    /// depth, is replaced by its projection on the import's context: `T: Into<Database>` becomes
    /// `T: Into<<Self as HasDatabaseType>::Database>`. The alias of an open import is replaced in
    /// the same way.
    pub fn add_late_predicates(
        &self,
        mut predicates: Vec<WherePredicate>,
        generics: &mut Generics,
    ) -> syn::Result<()> {
        if predicates.is_empty() {
            return Ok(());
        }

        let grounded = self.resolved_specs()?;
        let mut visitor = SubstituteAbstractTypes::new(&grounded);

        for predicate in predicates.iter_mut() {
            visitor.visit_where_predicate_mut(predicate);
        }

        generics.make_where_clause().predicates.extend(predicates);

        Ok(())
    }

    /// Substitutes the imports in a trait and adds their bounds.
    pub fn transform_item_trait(&self, item_trait: &mut ItemTrait) -> syn::Result<()> {
        if self.attributes.is_empty() {
            return Ok(());
        }

        let grounded = self.resolved_specs()?;

        // The open rewrite runs only on impls. No trait here holds both an open import and a
        // body: `#[cgp_component]` and the getters, whose traits can hold default methods, reject
        // the import, and the other hosts' traits hold signatures alone.
        SubstituteAbstractTypes::new(&grounded).visit_item_trait_mut(item_trait);

        let self_type: Type = parse_internal! { Self };

        for use_type in grounded.iter() {
            let trait_path = &use_type.trait_path;

            if use_type.context_type == self_type {
                // A `Self`-context import becomes a supertrait of the generated
                // trait, so the abstract type is available to every signature.
                item_trait
                    .supertraits
                    .push(parse_internal(trait_path.to_token_stream())?);
            } else {
                // A foreign `in Context` import rewrites signatures to name
                // `<Context as Trait>::Assoc`, so the trait must require
                // `Context: Trait` for those paths to be well-formed. Without
                // this bound the constraint would be silently dropped, leaving a
                // signature that only compiles when `Context`'s bound happens to
                // be supplied elsewhere. The type-equality (`= T`) and `open`
                // forms are impl-side pins and are deliberately *not* added here.
                let context_type = &use_type.context_type;

                item_trait
                    .generics
                    .make_where_clause()
                    .predicates
                    .push(parse_internal! {
                        #context_type: #trait_path
                    });
            }
        }

        Ok(())
    }

    /// Substitutes the imports in an impl and adds their bounds.
    pub fn transform_item_impl(&self, item_impl: &mut ItemImpl) -> syn::Result<()> {
        if self.attributes.is_empty() {
            return Ok(());
        }

        let grounded = self.resolved_specs()?;

        // The open rewrite runs first, since the substitution would turn a variant path such as
        // `Outcome::Held` into a qualified path, unstable in a struct expression.
        if let Some(mut open) = OpenModuleTypes::new(&grounded) {
            open.visit_item_impl_mut(item_impl);
        }

        SubstituteAbstractTypes::new(&grounded).visit_item_impl_mut(item_impl);

        let predicates = derive_use_type_predicates(&grounded)?;

        item_impl
            .generics
            .make_where_clause()
            .predicates
            .extend(predicates);

        Ok(())
    }
}
