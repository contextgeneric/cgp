//! `Self::f()` in a provider for a concrete context, over contexts that a bare path does not name.
//!
//! `Self` means the context, so a call through it reaches the function that the context has, for a
//! tuple, an array, a reference, a type in parentheses, and a type that a `macro_rules!` macro
//! passes on. The same holds in the body of a macro, where a context with arguments needs a
//! turbofish.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_impl.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_impl.md.
#![allow(unused_parens)]

use core::any::type_name;

use cgp::prelude::*;

pub struct App;

// Every type has a label, the provider included, so a `Self` that stayed the provider would
// compile and give the wrong one.
pub trait HasLabel {
    fn label() -> &'static str {
        type_name::<Self>()
    }
}

impl<T: ?Sized> HasLabel for T {}

#[cgp_component(Labeler)]
pub trait CanLabel {
    fn labels(&self) -> Vec<&'static str>;
}

#[cgp_impl(new LabelPlainTypes)]
impl Labeler for (u8, u16) {
    fn labels(&self) -> Vec<&'static str> {
        let label = Self::label();

        vec![label, Self::label()]
    }
}

#[cgp_impl(LabelPlainTypes)]
impl Labeler for [u8; 2] {
    fn labels(&self) -> Vec<&'static str> {
        let label = Self::label();

        vec![label, Self::label()]
    }
}

#[cgp_impl(LabelPlainTypes)]
impl Labeler for &[u8] {
    fn labels(&self) -> Vec<&'static str> {
        let label = Self::label();

        vec![label, Self::label()]
    }
}

#[cgp_impl(new LabelInParentheses)]
impl Labeler for (App) {
    fn labels(&self) -> Vec<&'static str> {
        let label = Self::label();

        vec![label, Self::label()]
    }
}

macro_rules! label_type {
    ($provider:ident, $context:ty) => {
        #[cgp_impl(new $provider)]
        impl Labeler for $context {
            fn labels(&self) -> Vec<&'static str> {
                let label = Self::label();

                vec![label, Self::label()]
            }
        }
    };
}

label_type!(LabelFragment, App);
label_type!(LabelGenericFragment, Option<App>);

#[track_caller]
fn check_labels<Provider, Context>(context: Context)
where
    Provider: Labeler<Context>,
{
    assert_eq!(Provider::labels(&context), [type_name::<Context>(); 2]);
}

// Property: for all contexts, `Self::f()` in a provider's body calls the context's `f`, as in an
//   impl of a plain trait for that context, outside a macro's body and inside one.
#[test]
fn a_call_through_self_reaches_the_context() {
    check_labels::<LabelPlainTypes, _>((1u8, 2u16));
    check_labels::<LabelPlainTypes, _>([1u8, 2]);
    check_labels::<LabelPlainTypes, &[u8]>(&[1]);
    check_labels::<LabelInParentheses, _>(App);
    check_labels::<LabelFragment, _>(App);
    check_labels::<LabelGenericFragment, _>(Some(App));
}

#[derive(Debug, PartialEq)]
pub enum Slot<T> {
    Filled(T),
    Sized { size: T },
    Empty,
}

#[cgp_component(SlotReader)]
pub trait CanReadSlot<T> {
    fn slots(&self, value: T) -> Vec<Slot<T>>;

    fn is_empty(&self) -> bool;
}

#[cgp_impl(new ReadSlot)]
impl<T: Clone> SlotReader<T> for Slot<T> {
    fn slots(&self, value: T) -> Vec<Slot<T>> {
        vec![
            Self::Filled(value.clone()),
            Self::Sized { size: value },
            Self::Empty,
        ]
    }

    fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }
}

// Property: for all variants `V` of a generic context, `Self::V` names it in the body of a macro,
//   as an expression and as a pattern.
#[test]
fn self_names_a_variant_of_a_generic_context_in_a_macro() {
    let slot = Slot::Filled(1u8);

    assert_eq!(
        ReadSlot::slots(&slot, 2),
        [Slot::Filled(2), Slot::Sized { size: 2 }, Slot::Empty]
    );
    assert!(!<ReadSlot as SlotReader<_, u8>>::is_empty(&slot));
    assert!(<ReadSlot as SlotReader<_, u8>>::is_empty(&Slot::Empty));
}
