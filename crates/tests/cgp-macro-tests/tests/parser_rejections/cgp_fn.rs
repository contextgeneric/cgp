//! `#[cgp_fn]` rejects the implicit-argument shapes it cannot lower: an implicit
//! argument on a function that lacks a `self` receiver, a `mut` binding pattern on an
//! implicit argument, a `&mut` implicit argument that is not the sole implicit
//! (its exclusive borrow of the context would conflict with reading any other
//! field), a `&mut`-reference implicit under a `&self` receiver (a mutable field
//! read requires `&mut self`), an optional slice reference (the `Option<&T>` form
//! would read an unsized `Option<[T]>` field), a malformed `#[implicit]` attribute,
//! a getter on a form that cannot name one, a source that is not an earlier argument
//! or whose type cannot have the field, and a mutable read from a source. Each is a
//! rejection the macro makes during expansion (a returned `Err`), so it is pinned by
//! driving the entrypoint directly here rather than by a `trybuild` compile-fail fixture, which is
//! reserved for input the macro accepts but whose expansion then fails to compile.
//! One case pins a Known issue instead:
//! a function named with a raw identifier makes the macro panic.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_fn.md (Tests) for these failure cases,
//! and cgp-knowledge-base/cgp/reference/attributes/implicit.md for the user-facing rules on where
//! `#[implicit]` may appear.

use quote::quote;

use super::{assert_macro_rejects, assert_macro_rejects_with};

/// The message of every malformed `#[implicit]` attribute.
const MALFORMED_IMPLICIT: &str = "`#[implicit]` takes nothing, a getter type, a source, or both, \
                                  as `#[implicit(CloneField)]`, `#[implicit(in foo)]`, or \
                                  `#[implicit(CloneField in foo)]`";

/// The message of a read from the context in a function without `self`.
const READ_WITHOUT_SELF: &str = "an implicit argument without a source reads its field from \
                                 `self`, which this function does not take; add `self`, or read \
                                 from an earlier argument, as `#[implicit(in foo)]`";

#[test]
fn rejects_implicit_arg_without_self() {
    // The value of an implicit argument is read from a field of `self`, so a
    // function that declares one without a `self` receiver has nowhere to read
    // from and is rejected.
    assert_macro_rejects_with(
        "cgp_fn with an implicit argument but no self",
        READ_WITHOUT_SELF,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn rectangle_area(#[implicit] width: f64) -> f64 {
                        width
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_mut_pattern_on_implicit_arg() {
    // An implicit argument is bound to the injected field value; a `mut` binding
    // pattern is rejected so the read stays immutable (clone the value inside the
    // body to get a mutable local).
    assert_macro_rejects("cgp_fn with a `mut` implicit argument pattern", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                pub fn rectangle_area(&self, #[implicit] mut width: f64) -> f64 {
                    width
                }
            ),
        )
    });
}

#[test]
fn rejects_mutable_implicit_with_other_implicit() {
    // A `&mut` implicit reads through `get_field_mut`, borrowing the whole context
    // exclusively for the rest of the body, so it cannot share a function with any
    // other implicit read; the macro rejects the combination rather than emit an
    // impl that fails to borrow-check. (A lone `&mut` implicit, or any number of
    // purely immutable implicits, is accepted.)
    assert_macro_rejects_with(
        "cgp_fn with a &mut implicit alongside another implicit",
        "a `&mut` implicit argument must be the only one that reads from `self`, since its mutable \
         borrow of the context conflicts with reading any other field",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn append_note(
                        &mut self,
                        #[implicit] buffer: &mut String,
                        #[implicit] note: &str,
                    ) {
                        buffer.push_str(note);
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_mut_slice_implicit_without_mut_self() {
    // A `&mut [T]` implicit reads the field through `get_field_mut`, which requires a
    // `&mut self` receiver. Under a plain `&self` receiver the mutable slice is
    // rejected, mirroring the `&mut T` case. (With `&mut self` the same argument is
    // accepted and reads through an `AsMut<[T]>` bound.)
    assert_macro_rejects("cgp_fn with a `&mut [T]` implicit under `&self`", || {
        cgp_macro_lib::cgp_fn(
            quote!(),
            quote!(
                fn zero_all(&self, #[implicit] items: &mut [u8]) {
                    let _ = items;
                }
            ),
        )
    });
}

#[test]
fn rejects_mut_option_implicit_without_mut_self() {
    // An `Option<&mut T>` implicit reads the field mutably through `get_field_mut`
    // and `.as_mut()`, so — like any mutable field read — it requires a `&mut self`
    // receiver and is rejected under a plain `&self` receiver. (With `&mut self` the
    // same argument is accepted.)
    assert_macro_rejects(
        "cgp_fn with an `Option<&mut T>` implicit under `&self`",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    fn take_slot(&self, #[implicit] slot: Option<&mut u8>) {
                        let _ = slot;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_optional_slice_implicit() {
    // An implicit argument shares the getters' field-type forms, so `Option<&[u8]>`
    // is rejected the same way: it would read an unsized `Option<[u8]>` field.
    assert_macro_rejects_with(
        "cgp_fn with an `Option<&[u8]>` implicit",
        "`Option<&[u8]>` would read an `Option<[u8]>` field, which cannot exist because a slice is unsized; read an `Option<Vec<u8>>` field as `Option<&Vec<u8>>` instead",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    fn count_items(&self, #[implicit] items: Option<&[u8]>) -> usize {
                        items.map_or(0, |items| items.len())
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_implicit_attr_with_empty_arguments() {
    // `#[implicit]` takes nothing, a getter type, a source, or both; an empty list is
    // rejected with a spanned error rather than left on the parameter.
    assert_macro_rejects_with(
        "cgp_fn with a `#[implicit()]` attribute",
        MALFORMED_IMPLICIT,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(&self, #[implicit()] name: &str) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_implicit_attr_with_multiple_getters() {
    // Concern: two getter types fell through to syn's unexpected-token error instead of
    // the malformed-attribute message.
    // Handled: parse_implicit_attr maps a failed getter parse to the same spanned message
    // as the other malformed forms.
    assert_macro_rejects_with(
        "cgp_fn with two getter types in `#[implicit(...)]`",
        MALFORMED_IMPLICIT,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(&self, #[implicit(CloneField, UseField)] name: String) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_implicit_attr_with_malformed_getter_type() {
    // Concern: a syntactically invalid getter type could surface syn's parse error
    // instead of the malformed-attribute message.
    // Handled: parse_implicit_attr maps a failed getter parse to the same spanned message
    // as the other malformed forms.
    assert_macro_rejects_with(
        "cgp_fn with a malformed getter type in `#[implicit(...)]`",
        MALFORMED_IMPLICIT,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(&self, #[implicit(CloneField<)] name: String) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_implicit_attr_name_value() {
    // The name-value form `#[implicit = ...]` is likewise rejected: `#[implicit]`
    // takes nothing or a list.
    assert_macro_rejects_with(
        "cgp_fn with a `#[implicit = ...]` attribute",
        MALFORMED_IMPLICIT,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(&self, #[implicit = 1] name: &str) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_getter_on_mutable_implicit() {
    assert_macro_rejects_with(
        "cgp_fn with a getter on a `&mut` implicit",
        "`#[implicit(...)]` cannot name a getter on a mutable implicit argument; a getter \
         would need `MutFieldGetter`, which `ChainGetters` lacks; read the field with a \
         bare `#[implicit]`",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn set(&mut self, #[implicit(CloneField)] value: &mut u8) {
                        *value = 1;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_getter_on_str_implicit() {
    assert_macro_rejects_with(
        "cgp_fn with a getter on a `&str` implicit",
        "`#[implicit(...)]` cannot name a getter on a `&str` argument; a `FieldGetter`'s \
         `Value` is `Sized`, so `Value = str` cannot hold; read a `&String` argument instead",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(&self, #[implicit(CloneField)] name: &str) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_getter_on_slice_implicit() {
    assert_macro_rejects_with(
        "cgp_fn with a getter on a `&[T]` implicit",
        "`#[implicit(...)]` cannot name a getter on a `&[T]` argument; a `FieldGetter`'s \
         `Value` is `Sized`, so `Value = [T]` cannot hold; read a `&Vec<T>` argument instead",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn count(&self, #[implicit(CloneField)] items: &[u8]) {
                        let _ = items;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_getter_on_option_ref_implicit() {
    assert_macro_rejects_with(
        "cgp_fn with a getter on an `Option<&T>` implicit",
        "`#[implicit(...)]` cannot name a getter on an `Option<&...>` argument; without a \
         conversion the read would be an owned value that borrows from the context, and a \
         `ValueGetter`'s value cannot borrow; read `&Option<T>` instead",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn slot(&self, #[implicit(CloneField)] slot: Option<&u8>) {
                        let _ = slot;
                    }
                ),
            )
        },
    );
}

#[test]
fn rejects_getter_on_mref_implicit() {
    assert_macro_rejects_with(
        "cgp_fn with a getter on an `MRef` implicit",
        "`#[implicit(...)]` cannot name a getter on an `MRef` argument; without a \
         conversion the read would be an owned value that borrows from the context, and a \
         `ValueGetter`'s value cannot borrow; read `&T` instead",
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn borrowed(&self, #[implicit(CloneField)] name: MRef<'_, String>) {
                        let _ = name;
                    }
                ),
            )
        },
    );
}

#[test]
#[should_panic(expected = "is not a valid Ident")]
fn panics_on_raw_function_name() {
    // A Known issue rather than an intended rejection: the default trait name is
    // built from the raw spelling, so `fn r#type` yields `R#type`, which is not a
    // valid identifier, and the macro panics instead of returning an error. The
    // fix is to unraw the name first; this test then becomes a behavioral test.
    let _ = cgp_macro_lib::cgp_fn(
        quote!(),
        quote! {
            fn r#type(&self) -> u64 {
                1
            }
        },
    );
}

/// Asserts that each function is rejected with its message.
#[track_caller]
fn assert_each_rejected_with(cases: Vec<(&str, &str, proc_macro2::TokenStream)>) {
    for (label, message, function) in cases {
        assert_macro_rejects_with(label, message, || cgp_macro_lib::cgp_fn(quote!(), function));
    }
}

#[test]
fn rejects_a_source_that_is_not_an_earlier_argument() {
    // Relies on: find_source's postcondition. One input for each of its errors checks the message,
    // which the reference document states.
    assert_each_rejected_with(vec![
        (
            "a source that no argument is named",
            "`#[implicit(in request)]` reads from an earlier argument, but no argument is named \
             `request`",
            quote!(
                pub fn name_of(&self, message: &Message, #[implicit(in request)] name: &str) {}
            ),
        ),
        (
            "a source after the argument that reads from it",
            "the source `request` stands after the argument that reads from it; move `request` \
             before that argument",
            quote!(
                pub fn name_of(&self, #[implicit(in request)] name: &str, request: &Request) {}
            ),
        ),
        (
            "an argument that names itself",
            "the implicit argument `name` cannot be its own source; name an earlier argument, or \
             write `#[implicit]` to read the field from `self`",
            quote!(
                pub fn name_of(&self, #[implicit(in name)] name: &str) {}
            ),
        ),
        (
            "a source inside a pattern",
            "the source `request` is bound inside a pattern, so its type is not written; bind the \
             whole argument to a name, and read from that name",
            quote!(
                pub fn name_of(
                    &self,
                    (request, id): (Request, u32),
                    #[implicit(in request)] name: &str,
                ) {
                }
            ),
        ),
        (
            "`self` as a source",
            "an implicit argument without a source reads its field from `self`; leave `in self` out",
            quote!(
                pub fn name_of(&self, #[implicit(in self)] name: &str) {}
            ),
        ),
    ]);
}

#[test]
fn rejects_a_source_whose_type_cannot_have_the_field() {
    // Relies on: owner_of's postcondition. One input for each of its errors checks the message,
    // which the reference document states.
    assert_each_rejected_with(vec![
        (
            "a `&str` source",
            "a `&str` cannot be the source of an implicit argument, since it has no fields; a \
             source is a `T`, a `&T`, or a `&mut T` whose type has the field",
            quote!(
                pub fn name_of(&self, request: &str, #[implicit(in request)] name: &str) {}
            ),
        ),
        (
            "a slice source",
            "a slice cannot be the source of an implicit argument, since it has no fields; a \
             source is a `T`, a `&T`, or a `&mut T` whose type has the field",
            quote!(
                pub fn name_of(&self, request: &[Request], #[implicit(in request)] name: &str) {}
            ),
        ),
        (
            "a trait object source",
            "a trait object cannot be the source of an implicit argument, since it has no fields; \
             a source is a `T`, a `&T`, or a `&mut T` whose type has the field",
            quote!(
                pub fn name_of(&self, request: &dyn Request, #[implicit(in request)] name: &str) {}
            ),
        ),
        (
            "an `Option<&T>` source, from an implicit argument",
            "an `Option<&T>` cannot be the source of an implicit argument, since it may hold no \
             value to read from; take a `&T`, or match the option in the body",
            quote!(
                pub fn name_of(
                    &self,
                    #[implicit] request: Option<&Request>,
                    #[implicit(in request)] name: &str,
                ) {
                }
            ),
        ),
        (
            "an `MRef` source",
            "an `MRef` cannot be the source of an implicit argument; take a `&T` instead",
            quote!(
                pub fn name_of(
                    &self,
                    request: MRef<'_, Request>,
                    #[implicit(in request)] name: &str,
                ) {
                }
            ),
        ),
        (
            "an `impl Trait` source",
            "the source's type holds an `impl Trait`, which the `where` clause of the impl cannot \
             name; name the type with a generic parameter instead",
            quote!(
                pub fn name_of(&self, request: &impl Request, #[implicit(in request)] name: &str) {}
            ),
        ),
        (
            "a source whose type leaves out a lifetime",
            "the source's type leaves out a lifetime, which the `where` clause of the impl cannot \
             infer; name the lifetime, as in `&Request<'a>`",
            quote!(
                pub fn name_of(&self, request: &Request<'_>, #[implicit(in request)] name: &str) {}
            ),
        ),
    ]);
}

#[test]
fn rejects_a_mutable_read_from_a_source() {
    // Concern: a mutable read of an `Option` borrows through the reference inside it.
    // Handled: both forms give the read a `mut`, which the extraction rejects for a source, also
    //   under `&mut self`, and before the message of a getter on a mutable argument.
    const MESSAGE: &str = "an implicit argument cannot read its source mutably; read the field from \
                           `self`, or bound the source's type by `HasFieldMut` and read the field \
                           in the body";

    assert_each_rejected_with(vec![
        (
            "a `&mut` read from a source",
            MESSAGE,
            quote!(
                pub fn rename(
                    &self,
                    request: &mut Request,
                    #[implicit(in request)] name: &mut String,
                ) {
                }
            ),
        ),
        (
            "an `Option<&mut T>` read from a source, through a getter",
            MESSAGE,
            quote!(
                pub fn rename(
                    &mut self,
                    request: &mut Request,
                    #[implicit(CloneField in request)] name: Option<&mut String>,
                ) {
                }
            ),
        ),
    ]);
}

#[test]
fn rejects_a_read_from_the_context_without_self_beside_a_source() {
    // Property: a function without `self` needs a source on every implicit argument.
    // Reaches: the first implicit argument has a source, so only the second reads from `self`.
    assert_macro_rejects_with(
        "cgp_fn without self, with one of two implicit arguments lacking a source",
        READ_WITHOUT_SELF,
        || {
            cgp_macro_lib::cgp_fn(
                quote!(),
                quote!(
                    pub fn greet(
                        request: &Request,
                        #[implicit(in request)] name: &str,
                        #[implicit] greeting: &str,
                    ) {
                    }
                ),
            )
        },
    );
}
