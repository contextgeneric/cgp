//! The test of `owner_of`, which finds the type that has the field of a source, and how the read
//! borrows the source.

use cgp_macro_core::types::implicits::{OwnerError, SourceBorrow, owner_of};
use syn::Type;

fn parse(ty: &str) -> Type {
    syn::parse_str(ty).unwrap_or_else(|error| panic!("parsing `{ty}` failed: {error}"))
}

/// Each accepted form of a source's type, with its owner and the borrow of the read.
const ACCEPTED: &[(&str, &str, SourceBorrow)] = &[
    ("&Foo", "Foo", SourceBorrow::AsIs),
    ("&'a Foo", "Foo", SourceBorrow::AsIs),
    ("Foo", "Foo", SourceBorrow::Ref),
    ("&mut Foo", "Foo", SourceBorrow::Reborrow),
    ("&(Foo)", "Foo", SourceBorrow::AsIs),
    ("&Self", "Self", SourceBorrow::AsIs),
    ("&Self::Foo", "Self::Foo", SourceBorrow::AsIs),
    // A pointer to a type with the field, whose reads go through `Deref`.
    ("&&'a Foo", "&'a Foo", SourceBorrow::AsIs),
    ("Arc<Foo>", "Arc<Foo>", SourceBorrow::Ref),
    // An `Option` of a value has the form of any other type.
    ("&Option<Foo>", "Option<Foo>", SourceBorrow::AsIs),
    ("&Request<'a>", "Request<'a>", SourceBorrow::AsIs),
    ("&Request<'static>", "Request<'static>", SourceBorrow::AsIs),
    // A function type binds the lifetimes that its arguments leave out.
    ("&Handler<fn(&u8)>", "Handler<fn(&u8)>", SourceBorrow::AsIs),
    (
        "&Handler<fn(Request<'_>) -> &u8>",
        "Handler<fn(Request<'_>) -> &u8>",
        SourceBorrow::AsIs,
    ),
    ("&Box<dyn Fn(&u8)>", "Box<dyn Fn(&u8)>", SourceBorrow::AsIs),
];

/// Each rejected form of a source's type, with its error.
const REJECTED: &[(&str, OwnerError)] = &[
    ("&str", OwnerError::Str),
    ("&mut str", OwnerError::Str),
    ("&[Foo]", OwnerError::Slice),
    ("&dyn Foo", OwnerError::TraitObject),
    ("&(dyn Foo + Send)", OwnerError::TraitObject),
    ("Option<&Foo>", OwnerError::OptionRef),
    ("Option<&'a mut Foo>", OwnerError::OptionRef),
    ("MRef<'_, Foo>", OwnerError::MRef),
    ("MRef<'a, Foo>", OwnerError::MRef),
    ("impl Foo", OwnerError::ImplTrait),
    ("&impl Foo", OwnerError::ImplTrait),
    ("&Vec<impl Foo>", OwnerError::ImplTrait),
    ("&Request<'_>", OwnerError::ElidedLifetime),
    ("Request<'_>", OwnerError::ElidedLifetime),
    ("&Vec<&u8>", OwnerError::ElidedLifetime),
    ("&&Foo", OwnerError::ElidedLifetime),
    ("&(&u8, u8)", OwnerError::ElidedLifetime),
];

// Property: the postcondition of owner_of on each accepted form.
#[test]
fn owner_of_gives_the_owner_and_borrow_of_each_accepted_form() {
    for (ty, owner, borrow) in ACCEPTED {
        assert_eq!(
            owner_of(&parse(ty)),
            Ok((parse(owner), *borrow)),
            "the source type `{ty}`",
        );
    }
}

// Property: the postcondition of owner_of on each rejected form.
#[test]
fn owner_of_names_the_error_of_each_rejected_form() {
    for (ty, error) in REJECTED {
        assert_eq!(owner_of(&parse(ty)), Err(*error), "the source type `{ty}`");
    }
}
