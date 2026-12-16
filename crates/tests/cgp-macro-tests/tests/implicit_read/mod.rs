//! The exhaustive test of `implicit_read`'s getter table.

use cgp_macro_core::types::getter::FieldMode;
use cgp_macro_core::types::implicits::{GetterRejection, ImplicitRead, implicit_read};
use syn::token::Mut;
use syn::{Type, parse_quote};

type ExpectedRead = (
    Option<Type>,
    FieldMode,
    Option<Mut>,
    Result<ImplicitRead, GetterRejection>,
);

fn expected_reads() -> Vec<ExpectedRead> {
    let getter = || Some(parse_quote!(CloneField));
    let getter_value = || Ok(ImplicitRead::Value(parse_quote!(CloneField)));
    let getter_borrow = || Ok(ImplicitRead::Borrow(parse_quote!(CloneField)));
    let copy_field = || {
        Ok(ImplicitRead::Value(parse_quote!(
            ::cgp::macro_prelude::CopyField
        )))
    };
    let field = || Ok(ImplicitRead::Field);
    let mut_token = || Some(parse_quote!(mut));

    vec![
        (None, FieldMode::Reference, None, field()),
        (None, FieldMode::OptionRef, None, field()),
        (None, FieldMode::OptionStr, None, field()),
        (None, FieldMode::MRef, None, field()),
        (None, FieldMode::Str, None, field()),
        (None, FieldMode::Copy, None, copy_field()),
        (None, FieldMode::Slice, None, field()),
        (None, FieldMode::Reference, mut_token(), field()),
        (None, FieldMode::OptionRef, mut_token(), field()),
        (None, FieldMode::OptionStr, mut_token(), field()),
        (None, FieldMode::Str, mut_token(), field()),
        (None, FieldMode::Slice, mut_token(), field()),
        (getter(), FieldMode::Reference, None, getter_borrow()),
        (
            getter(),
            FieldMode::OptionRef,
            None,
            Err(GetterRejection::OptionRef),
        ),
        (
            getter(),
            FieldMode::OptionStr,
            None,
            Err(GetterRejection::OptionRef),
        ),
        (getter(), FieldMode::MRef, None, Err(GetterRejection::MRef)),
        (getter(), FieldMode::Str, None, Err(GetterRejection::Str)),
        (getter(), FieldMode::Copy, None, getter_value()),
        (
            getter(),
            FieldMode::Slice,
            None,
            Err(GetterRejection::Slice),
        ),
        (
            getter(),
            FieldMode::Reference,
            mut_token(),
            Err(GetterRejection::Mutable),
        ),
        (
            getter(),
            FieldMode::OptionRef,
            mut_token(),
            Err(GetterRejection::Mutable),
        ),
        (
            getter(),
            FieldMode::OptionStr,
            mut_token(),
            Err(GetterRejection::Mutable),
        ),
        (
            getter(),
            FieldMode::Str,
            mut_token(),
            Err(GetterRejection::Mutable),
        ),
        (
            getter(),
            FieldMode::Slice,
            mut_token(),
            Err(GetterRejection::Mutable),
        ),
    ]
}

// Property: for all (getter, mode, field_mut) meeting implicit_read's precondition, the result
// matches the getter table of the design: Value for an owned argument, Borrow for a &T with a
// getter, Field for a bare reference form, and the form's rejection otherwise.
#[test]
fn implicit_read_follows_the_getter_table_for_every_form() {
    let cases = expected_reads();
    assert_eq!(cases.len(), 24);

    for (getter, mode, field_mut, expected) in cases {
        assert_eq!(
            implicit_read(getter.clone(), &mode, field_mut),
            expected,
            "read of {mode:?} with getter {getter:?} and mut {field_mut:?}",
        );
    }
}
