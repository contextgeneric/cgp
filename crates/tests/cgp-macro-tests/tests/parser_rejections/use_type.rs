//! `#[use_type]` rejects imports it cannot lower unambiguously: a type-equality
//! constraint on a `#[cgp_component]` trait, two imports that resolve to the same
//! identifier or alias — whether across specs or within one braced list, and on any
//! host macro — and an import list whose contexts resolve through one another in a
//! cycle, which has no valid grounding order. An `open` import is rejected with an
//! equality and on `#[cgp_component]` and the getters, with a binding or a bound among its own
//! arguments, and a plain import of a generic associated type, which only an `open` import names
//! with its arguments.
//!
//! Property: for every import list above, the host macro returns `Err`, with the message a case
//! pins where the message is `#[use_type]`'s own; `use_type_desugar` checks the accepted forms.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/use_type.md (Tests) for
//! these failure cases and cgp-knowledge-base/cgp/reference/attributes/use_type.md for
//! the user-facing semantics.

use quote::quote;

use super::{assert_macro_rejects, assert_macro_rejects_with};

#[test]
fn rejects_equality_on_component() {
    // A component trait definition cannot pin an abstract type to a concrete one,
    // so the `= ...` equality form is refused on `#[cgp_component]`.
    assert_macro_rejects("use_type equality on a component trait", || {
        cgp_macro_lib::cgp_component(
            quote!(AreaCalculator),
            quote!(
                #[use_type(HasScalarType.{Scalar = f64})]
                pub trait CanCalculateArea {
                    fn area(&self) -> Scalar;
                }
            ),
        )
    });
}

#[test]
fn rejects_duplicate_alias_across_specs() {
    // Two specs importing under the same bare name would make the substitution
    // silently pick one and drop the other, so it is rejected.
    assert_macro_rejects("use_type duplicate alias across specs", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasFooType.Foo, HasBarType.Foo)]
                pub fn do_foo(&self) -> Foo {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_duplicate_alias_on_component() {
    // The same duplicate check applies to a component trait, not only to impls
    // and functions.
    assert_macro_rejects("use_type duplicate alias on a component trait", || {
        cgp_macro_lib::cgp_component(
            quote!(FooProvider),
            quote!(
                #[use_type(HasErrorType.Error, HasOtherErrorType.Error)]
                pub trait CanFoo {
                    fn foo(&self) -> Error;
                }
            ),
        )
    });
}

#[test]
fn rejects_self_referential_context() {
    // An import whose `in Context` names its own alias asks for the context to be
    // grounded before itself — a one-node cycle.
    assert_macro_rejects("use_type import whose context is its own alias", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasAType.A in A)]
                pub fn get_a(&self) -> A {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_context_cycle_between_specs() {
    // Two imports each naming the other's alias as its context: every grounding
    // order needs one of the two resolved first, so neither can be.
    assert_macro_rejects("use_type contexts forming a two-spec cycle", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasAType.A in B, HasBType.B in A)]
                pub fn deep(&self) -> A {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_context_cycle_across_three_specs() {
    // The cycle is found however long it is, so a three-hop loop is rejected the
    // same way — a search that only compared adjacent pairs would miss this.
    assert_macro_rejects("use_type contexts forming a three-spec cycle", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasAType.A in C, HasBType.B in A, HasCType.C in B)]
                pub fn deep(&self) -> A {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_cycle_through_a_trait_argument() {
    // Grounding resolves an alias in a trait path's generic arguments as well as in
    // an `in Context` clause, so a cycle running through that position is a cycle
    // too: `HasPoolType<Pool>` needs `Pool`, which is projected against it.
    assert_macro_rejects("use_type cycle through a trait argument", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasPoolType<Pool>.Pool)]
                pub fn get_pool(&self) -> Pool {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_cycle_on_component() {
    // The cycle check runs on a component trait definition too, not only on impls
    // and functions, since grounding is the same three-step transform there.
    assert_macro_rejects("use_type context cycle on a component trait", || {
        cgp_macro_lib::cgp_component(
            quote!(FooProvider),
            quote!(
                #[use_type(HasAType.A in B, HasBType.B in A)]
                pub trait CanFoo {
                    fn foo(&self) -> A;
                }
            ),
        )
    });
}

#[test]
fn rejects_duplicate_alias_within_one_braced_list() {
    // Two entries of one braced list aliasing to the same name are also a
    // duplicate, even though they belong to the same trait.
    assert_macro_rejects("use_type duplicate alias within one braced list", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                #[use_type(HasFooType.{Bar as Dup, Baz as Dup})]
                pub fn do_foo(&self) -> Dup {
                    todo!()
                }
            ),
        )
    });
}

#[test]
fn rejects_open_import_with_equality() {
    // An open import already pins the type to the module's alias, so a second pin would contradict
    // it.
    assert_macro_rejects_with(
        "use_type open import with an equality",
        "an open import pins the type to the module's alias; remove the `= ...`",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    #[use_type(Transfers.{open Amount = u64})]
                    pub fn amount(&self) -> Amount {
                        todo!()
                    }
                ),
            )
        },
    );
}

// Concern: a plain import has no pin, so a generic associated type's arguments would reach only
//   the projection, and `#[use_type]` keeps plain imports to bare names.
// Handled: the parser takes `<Args>` after an open name alone, and rejects them after a plain one
//   with a message that names the open form.
#[test]
fn rejects_plain_import_of_generic_associated_type() {
    assert_macro_rejects_with(
        "use_type plain import of a generic associated type",
        "a plain import cannot name a generic associated type; open it, as \
         `{open Name<Args>}`, or name it by hand, as `<Self as Trait>::Name<Args>`",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    #[use_type(Transfers.{Tagged<u8>})]
                    pub fn tagged(&self) -> u8 {
                        todo!()
                    }
                ),
            )
        },
    );
}

// Property: for all open imports whose own arguments hold a binding (`Name = T`) or a bound
//   (`Name: Trait`), the parser rejects the import with `TypeArgs`' message, since no associated
//   type's arguments take either, as the author's "Let's switch to TypeArgs then" gives; lifetimes,
//   types, and consts pass, as `use_type_desugar/open_parse.rs` checks.
// Reaches: each import is open and names one type without `as` or `=`, so the plain-import and
//   equality rejections do not fire, and the argument list is the first input the parser refuses.
// Inputs: a binding and a bound, each after a type argument, so the rejection comes from the
//   argument and not from the list's start.
#[test]
fn rejects_open_import_with_binding_or_bound_argument() {
    for (label, spec, message) in [
        (
            "binding",
            quote!(Tags.{open Tagged<u8, Item = u8>}),
            "associated bindings (`Name = ...`) are not allowed in type arguments",
        ),
        (
            "bound",
            quote!(Tags.{open Tagged<u8, Item: Clone>}),
            "associated type bounds (`Name: ...`) are not allowed in type arguments",
        ),
    ] {
        assert_macro_rejects_with(
            &format!("use_type open import with a {label} argument"),
            message,
            || {
                cgp_macro_lib::cgp_fn(
                    quote!(),
                    quote!(
                        #[use_type(#spec)]
                        pub fn tagged(&self) -> u8 {
                            todo!()
                        }
                    ),
                )
            },
        );
    }
}

// Concern: a component's trait can hold a default method whose body names an opened struct, and
//   `#[use_type]` runs no open rewrite on traits.
// Handled: every trait host parses its attributes through `CgpComponentAttributes`, which rejects
//   an open import, as it rejects the equality form, since the trait has no impl to carry the pin.
#[test]
fn rejects_open_import_on_component() {
    assert_macro_rejects_with(
        "use_type open import on a component trait with a default method",
        "Open imports cannot be used in component trait definition",
        || {
            cgp_macro_lib::cgp_component(
                quote!(AmountReader),
                quote!(
                    #[use_type(Transfers.{open Amount})]
                    pub trait CanReadAmount {
                        fn read(&self, amount: &Amount) -> u64 {
                            let Amount { cents, .. } = amount;
                            *cents
                        }
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_open_import_on_getters() {
    // `#[cgp_getter]` and `#[cgp_auto_getter]` parse the same component attributes, so they reject
    // an open import the same way.
    assert_macro_rejects_with(
        "use_type open import on a getter",
        "Open imports cannot be used in component trait definition",
        || {
            cgp_macro_lib::cgp_getter(
                quote!(),
                quote!(
                    #[use_type(Transfers.{open Amount})]
                    pub trait HasLimit {
                        fn limit(&self) -> &Amount;
                    }
                ),
            )
        },
    );

    assert_macro_rejects_with(
        "use_type open import on an auto getter",
        "Open imports cannot be used in component trait definition",
        || {
            cgp_macro_lib::cgp_auto_getter(
                quote!(),
                quote!(
                    #[use_type(Transfers.{open Amount})]
                    pub trait HasLimit {
                        fn limit(&self) -> &Amount;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_same_type_imported_plain_and_open() {
    // The plain and the open import would claim one name, which the duplicate check rejects as it
    // rejects any shared alias.
    assert_macro_rejects_with(
        "use_type plain and open import of one type",
        "Multiple abstract types cannot share the same identifier or alias",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    #[use_type(Transfers.{Amount, open Amount})]
                    pub fn amount(&self) -> Amount {
                        todo!()
                    }
                ),
            )
        },
    );
}
