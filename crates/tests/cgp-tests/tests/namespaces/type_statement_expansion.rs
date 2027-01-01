//! Canonical expansion of a `type Key = Type;` statement in `cgp_namespace!`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_namespace.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_namespace;

#[cgp_type]
pub trait HasLabelType {
    type Label;
}

use label_type_provider::Label;

// Shows: the one impl of the entry `Label: UseType<String>`, with the guard that `Label` is the key
// of an abstract type.
// Concern: a namespace renders its entries apart from a table, and could leave the guard out.
// Handled: both renderers take the generics of the impl, with the guard, from one function.
snapshot_cgp_namespace! {
    cgp_namespace! {
        new LabelNamespace {
            type Label = String;
        }
    }

    expand_type_statement_in_a_namespace(output) {
        insta::assert_snapshot!(output, @"
        ///Wiring table for the `LabelNamespace` namespace.
        pub struct __LabelNamespaceComponents;
        ///The `LabelNamespace` namespace's wiring table.
        pub trait LabelNamespace<__Table__> {
            ///The provider table the `LabelNamespace` namespace delegates to.
            type Delegate;
        }
        impl<__Table__> LabelNamespace<__Table__> for Label
        where
            TypeKey<Label>: ::core::marker::Sized,
        {
            type Delegate = UseType<String>;
        }
        ")
    }
}
