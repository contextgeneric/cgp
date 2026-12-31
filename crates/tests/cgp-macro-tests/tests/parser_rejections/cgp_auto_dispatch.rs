//! `#[cgp_auto_dispatch]` rejects the dispatch traits it cannot serve, and each case pins the
//! rejection's message:
//!
//! - **Items:** an associated const, an associated type with generic parameters or a `where`
//!   clause, and an item other than a method or an associated type.
//! - **Receivers:** a method without a `self` receiver, and a typed receiver such as
//!   `self: Box<Self>`.
//! - **`Self` outside the receiver:** in an argument, in a return type, in a method's bounds other
//!   than `Self: Sized`, and a supertrait's associated type projected on `Self`, including one
//!   whose name the trait's own associated type shares.
//! - **The trait's `where` clause:** a bound that names the trait's own associated type.
//! - **Methods:** a trait without one, with or without associated types.
//! - **Arguments:** any attribute argument.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md (Tests) for
//! these failure cases, and cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md for
//! the user-facing semantics.

use quote::quote;

use super::assert_macro_rejects_with;

#[test]
fn rejects_method_without_receiver() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch on a method without self",
        "Dispatcher method must have a self argument",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasArea {
                        fn unit_area() -> f64;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_associated_const() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with an associated const",
        "`#[cgp_auto_dispatch]` cannot serve a trait with an associated const, since nothing makes the variants agree on its value",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasArea {
                        const SIDES: u8;

                        fn area(&self) -> f64;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_typed_receiver() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch on a method with a typed receiver",
        "Dispatcher method receiver must be `self`, `&self`, or `&mut self`",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasArea {
                        fn area(self: Box<Self>) -> f64;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_attribute_arguments() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with an attribute argument",
        "`#[cgp_auto_dispatch]` takes no arguments",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(AreaDispatcher),
                quote!(
                    pub trait HasArea {
                        fn area(&self) -> f64;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_generic_associated_type() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with a generic associated type",
        "`#[cgp_auto_dispatch]` cannot serve an associated type with generic parameters or a `where` clause",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasItems {
                        type Item<'a>;

                        fn first(&self) -> Self::Item<'_>;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_associated_type_where_clause() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with an associated type's where clause",
        "`#[cgp_auto_dispatch]` cannot serve an associated type with generic parameters or a `where` clause",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasUnit {
                        type Unit
                        where
                            Self: Sized;

                        fn unit(&self) -> u8;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_item_other_than_method_or_type() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with a macro item",
        "Only methods and associated types are allowed in a dispatch trait",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasArea {
                        items!();

                        fn area(&self) -> f64;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_self_in_argument() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with `Self` in an argument",
        "the method `same_kind`'s signature names the dispatched type `Self` outside the receiver, which a variant's payload could not satisfy",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait CanCompare {
                        fn same_kind(&self, other: &Self) -> bool;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_self_in_return_type() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with `Self` in a return type",
        "the method `duplicate`'s signature names the dispatched type `Self` outside the receiver, which a variant's payload could not satisfy",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait CanDuplicate {
                        fn duplicate(&self) -> Self;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_self_in_method_bounds() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with `Self: Clone` on a method",
        "the method `name`'s bounds names the dispatched type `Self` outside the receiver, which a variant's payload could not satisfy",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasName {
                        fn name(&self) -> String
                        where
                            Self: Clone;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_supertrait_projection_on_self() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with a supertrait type projected on `Self`",
        "the method `check`'s signature projects a supertrait's associated type on `Self`, which `#[cgp_auto_dispatch]` cannot require each payload to share",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait CanCheck: HasErrorKind {
                        fn check(&self) -> Result<u8, Self::Error>;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_where_clause_on_own_associated_type() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with a trait where clause on its own associated type",
        "`#[cgp_auto_dispatch]` cannot serve a trait `where` clause that names the trait's own associated type `Unit`; bound the associated type itself, as `type Unit: …`",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasUnit
                    where
                        Self::Unit: Copy,
                    {
                        type Unit;

                        fn unit(&self) -> Self::Unit;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_supertrait_projection_named_as_an_own_type() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch with `<Self as Other>::Unit` beside its own `Unit`",
        "the method `other`'s signature projects a supertrait's associated type on `Self`, which `#[cgp_auto_dispatch]` cannot require each payload to share",
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasUnit: HasOtherUnit {
                        type Unit;

                        fn other(&self) -> <Self as HasOtherUnit>::Unit;
                    }
                ),
            )
        },
    );
}

/// What a trait without methods is rejected with.
const NEEDS_A_METHOD: &str = "`#[cgp_auto_dispatch]` needs at least one method, since only a method makes it require the trait of each variant's payload";

// Concern: the blanket impl takes its bounds on the payloads from the methods, so a marker trait
// would hold for an enum whose payloads do not implement it.
#[test]
fn rejects_trait_without_items() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch on a marker trait",
        NEEDS_A_METHOD,
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub unsafe trait Zeroable {}
                ),
            )
        },
    );
}

// Concern: the associated type of an enum comes from its first variant, and only a method's walk
// compares the other payloads with it.
#[test]
fn rejects_trait_with_associated_types_alone() {
    assert_macro_rejects_with(
        "cgp_auto_dispatch on a trait with an associated type and no method",
        NEEDS_A_METHOD,
        || {
            cgp_macro_lib::cgp_auto_dispatch(
                quote!(),
                quote!(
                    pub trait HasUnit {
                        type Unit;
                    }
                ),
            )
        },
    );
}
