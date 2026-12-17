//! How `find_dispatched_type` classifies each type: a use of the dispatched type, a supertrait
//! type projected on `Self` by hand, or neither.

use cgp_macro_core::types::attributes::{DispatchTarget, DispatchedTypeUse, find_dispatched_type};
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
