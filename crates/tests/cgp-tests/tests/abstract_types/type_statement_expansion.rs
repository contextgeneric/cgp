//! Canonical expansion of a `type Key = Type;` statement in `delegate_components!`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/delegate_components.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_delegate_components;

#[cgp_type]
pub trait HasLabelType {
    type Label;
}

use label_type_provider::Label;

pub struct App;

// Shows: the two impls of the entry `Label: UseType<String>`, and on the first impl alone the
// guard that `Label` is the key of an abstract type.
snapshot_delegate_components! {
    delegate_components! {
        App {
            type Label = String;
        }
    }

    expand_type_statement(output) {
        insta::assert_snapshot!(output, @"
        impl DelegateComponent<Label> for App
        where
            TypeKey<Label>: ::core::marker::Sized,
        {
            type Delegate = UseType<String>;
        }
        impl<__Context__, __Params__: ?Sized> IsProviderFor<Label, __Context__, __Params__>
        for App
        where
            UseType<String>: IsProviderFor<Label, __Context__, __Params__>,
        {}
        ")
    }
}

pub struct PathApp;

// Shows: the two impls of the entry for the same path, with the guard on the path's first type.
snapshot_delegate_components! {
    delegate_components! {
        PathApp {
            type @app.Label.u32 = String;
        }
    }

    expand_type_statement_by_path(output) {
        insta::assert_snapshot!(output, @"
        impl<
            __Wildcard__,
        > DelegateComponent<
            PathCons<
                Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>,
                PathCons<Label, PathCons<u32, __Wildcard__>>,
            >,
        > for PathApp
        where
            TypeKey<Label>: ::core::marker::Sized,
        {
            type Delegate = UseType<String>;
        }
        impl<
            __Wildcard__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<
            PathCons<
                Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>,
                PathCons<Label, PathCons<u32, __Wildcard__>>,
            >,
            __Context__,
            __Params__,
        > for PathApp
        where
            UseType<
                String,
            >: IsProviderFor<
                PathCons<
                    Symbol<3, Chars<'a', Chars<'p', Chars<'p', Nil>>>>,
                    PathCons<Label, PathCons<u32, __Wildcard__>>,
                >,
                __Context__,
                __Params__,
            >,
        {}
        ")
    }
}
