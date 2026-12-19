//! How `find_dispatched_type` classifies each type: a use of the dispatched type, a supertrait
//! type projected on `Self` by hand, or neither; and how `self_projection` reads a projection on
//! `Self`.

use cgp_macro_core::types::dispatch::{
    DispatchTarget, DispatchedTypeUse, find_dispatched_type, self_projection,
};
use syn::Type;

use super::ident;

#[derive(Debug, PartialEq)]
enum Verdict {
    None,
    Dispatched,
    HandWritten,
}

fn verdict(ty: &str, target: &DispatchTarget) -> Verdict {
    let ty: Type = syn::parse_str(ty).unwrap();

    match find_dispatched_type(&ty, target, &[ident("Summary")]) {
        None => Verdict::None,
        Some(DispatchedTypeUse::Dispatched(_)) => Verdict::Dispatched,
        Some(DispatchedTypeUse::HandWrittenSelfType(_)) => Verdict::HandWritten,
    }
}

// Property: the postcondition of `find_dispatched_type` for a `TypeParam(T)` target: a path
//   type without a leading `::` whose first segment is `T`, at any depth, is a use; nothing else
//   is.
// Inputs: `T` alone, a projection on it, `T` nested in a generic argument, a reference, a
//   tuple, and an `impl Trait`; and types that only resemble it: another parameter, a leading
//   `::T`, a path that ends in `T`, and `Self`.
#[test]
fn finds_the_type_parameter_at_any_depth() {
    let target = DispatchTarget::TypeParam(ident("T"));
    let cases = [
        ("T", Verdict::Dispatched),
        ("T::Item", Verdict::Dispatched),
        ("Vec<Option<T>>", Verdict::Dispatched),
        ("&'a mut T", Verdict::Dispatched),
        ("(u8, T)", Verdict::Dispatched),
        ("impl Iterator<Item = T>", Verdict::Dispatched),
        ("<T as Iterator>::Item", Verdict::Dispatched),
        ("U", Verdict::None),
        ("::T", Verdict::None),
        ("module::T", Verdict::None),
        ("Self", Verdict::None),
    ];

    for (ty, expected) in cases {
        assert_eq!(verdict(ty, &target), expected, "the verdict on `{ty}`");
    }
}

// Property: the postcondition of `find_dispatched_type` for the `Receiver` target: `Self` alone,
//   at any depth, is a use; `Self::X` and `<Self as Tr>::X` are hand-written supertrait types
//   unless `X` is one of the trait's own associated types, here `Summary`; other types are
//   neither.
#[test]
fn classifies_self_under_receiver_dispatch() {
    let target = DispatchTarget::Receiver;
    let cases = [
        ("Self", Verdict::Dispatched),
        ("&Self", Verdict::Dispatched),
        ("Vec<Self>", Verdict::Dispatched),
        ("Self::Error", Verdict::HandWritten),
        ("<Self as HasErrorType>::Error", Verdict::HandWritten),
        ("Option<Self::Error>", Verdict::HandWritten),
        ("Self::Summary", Verdict::None),
        ("<Self as CanSummarize>::Summary", Verdict::None),
        ("<Vec<Self> as IntoIterator>::Item", Verdict::Dispatched),
        ("<Self as CanSummarize<Self>>::Summary", Verdict::Dispatched),
        ("Error", Verdict::None),
        ("T", Verdict::None),
    ];

    for (ty, expected) in cases {
        assert_eq!(verdict(ty, &target), expected, "the verdict on `{ty}`");
    }
}

// Property: the postcondition of `self_projection`: `Some` exactly for `Self::X` without a leading
//   `::` and for `<Self as Tr>::X` whose path ends at `X`, giving `X` and, for the qualified form,
//   the last segment of `Tr`'s path.
// Inputs: both forms, a generic and a module-qualified trait, and the paths that only resemble
//   them: a leading `::`, a longer path, a projection on another type, a trait's own item path,
//   and `Self` alone.
#[test]
fn self_projection_names_the_trait_and_the_type() {
    // Each case: the type, and the trait and the associated type it projects, or `None`.
    type Case = (&'static str, Option<(Option<&'static str>, &'static str)>);
    let cases: [Case; 9] = [
        ("Self::Unit", Some((None, "Unit"))),
        ("<Self as HasUnit>::Unit", Some((Some("HasUnit"), "Unit"))),
        (
            "<Self as HasUnit<T>>::Unit",
            Some((Some("HasUnit"), "Unit")),
        ),
        (
            "<Self as crate::traits::HasUnit>::Unit",
            Some((Some("HasUnit"), "Unit")),
        ),
        ("::Self::Unit", None),
        ("Self::Unit::Inner", None),
        ("<T as HasUnit>::Unit", None),
        ("<Self as HasUnit>::Unit::Inner", None),
        ("Self", None),
    ];

    for (ty, expected) in cases {
        let ty: Type = syn::parse_str(ty).unwrap();
        let Type::Path(type_path) = &ty else {
            panic!("every case is a path type");
        };
        let found = self_projection(type_path).map(|projection| {
            (
                projection.trait_ident.map(ToString::to_string),
                projection.assoc_ident.to_string(),
            )
        });
        let expected =
            expected.map(|(trait_ident, assoc)| (trait_ident.map(str::to_owned), assoc.to_owned()));

        assert_eq!(
            found,
            expected,
            "`self_projection` of `{}`",
            quote::quote!(#ty)
        );
    }
}
