//! `#[derive(HasField)]` takes a struct alone, `#[derive(HasFields)]` a struct or an enum, and
//! `Symbol!` one string.
//!
//! See cgp-knowledge-base/cgp/reference/traits/has_field.md,
//! cgp-knowledge-base/cgp/reference/traits/has_fields.md, and
//! cgp-knowledge-base/cgp/reference/macros/symbol.md.

use quote::quote;

use super::assert_macro_rejects_with;

// Property: an item without a list of fields to read is rejected.
#[test]
fn has_field_rejects_an_enum_and_a_union() {
    assert_macro_rejects_with("derive(HasField) on an enum", "expected `struct`", || {
        cgp_macro_lib::derive_has_field(quote!(
            pub enum Shape {
                Circle(u32),
            }
        ))
    });

    assert_macro_rejects_with("derive(HasField) on a union", "expected `struct`", || {
        cgp_macro_lib::derive_has_field(quote!(
            pub union Value {
                int: u32,
                float: f32,
            }
        ))
    });
}

// Property: an item that is neither a product nor a sum of its fields is rejected.
#[test]
fn has_fields_rejects_a_union() {
    assert_macro_rejects_with(
        "derive(HasFields) on a union",
        "expect body to be either a struct or enum",
        || {
            cgp_macro_lib::derive_has_fields(quote!(
                pub union Value {
                    int: u32,
                    float: f32,
                }
            ))
        },
    );
}

// Property: a second token in `Symbol!` is rejected, and not dropped.
#[test]
fn symbol_rejects_a_second_token() {
    assert_macro_rejects_with("Symbol! with two strings", "unexpected token", || {
        cgp_macro_lib::Symbol(quote!("first" "second"))
    });
}
