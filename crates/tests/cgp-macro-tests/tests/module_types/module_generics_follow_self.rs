//! Every module type of a module with `#[generics]` takes the context and every module generic on
//! its alias and on every form over `Self`.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use cgp_macro_core::types::cgp_module::{
    RewriteInFunctions, context_alias, rewrite_impl_predicate, rewrite_self_projections,
};
use syn::visit_mut::VisitMut;
use syn::{Item, ItemFn, ItemType, Type, WherePredicate, parse_quote};

use super::{module_names_with_generics, text};

// Concern: a module type that took only the module generics it mentions gave its alias fewer
//   arguments than the trait, so an open import by the trait's arguments named it wrongly
//   (`E0107`).
// Handled: the capture rule gives every module type of a generic module every module generic, and
//   `context_alias` declares `Context` and all of them, which every form over `Self` follows.
// The rule is the author's answer that every type of a generic module captures all its generics,
//   the context included, and that the user uses them all.
// Property: for all module types `X` of a module with the generics `G`, the alias is
//   `X<Context, G, own>`, and each form over `Self` is `X<Self, G, args>`, whatever `X` mentions.
// Inputs: a type that mentions an abstract type and one module generic, a private type with its own
//   parameter that names the context as `Self`, a private type that mentions only an abstract type,
//   and a `pub` type that mentions only `Self` and one module generic, in an alias, a function, and
//   both predicate rewrites; each type's parameters are the capture rule's, and the expected forms
//   are written from the module-generics design's "Which types capture", not from a run of the
//   code.
#[test]
fn module_generics_follow_context_and_self() {
    let items: Vec<Item> = vec![
        parse_quote! { pub struct Amount { pub currency: Currency, pub tag: T, pub u: PhantomData<U> } },
        parse_quote! { struct Mismatch<V> { expected: T, other: V, rest: PhantomData<(Self, U)> } },
        parse_quote! { struct Plain { currency: Currency, rest: PhantomData<(T, U)> } },
        parse_quote! { pub struct Wrapper { pub inner: T, pub rest: PhantomData<(Self, U)> } },
    ];
    let (types, names) = module_names_with_generics(
        &items,
        &[
            ("Amount", &["Currency", "T", "U"]),
            ("Mismatch", &["Self", "T", "U"]),
            ("Plain", &["Currency", "T", "U"]),
            ("Wrapper", &["Self", "T", "U"]),
        ],
        &["T", "U"],
    );

    let imports = UseTypeAttributes {
        attributes: vec![syn::parse_str::<UseTypeAttribute>("HasCurrencyType.Currency").unwrap()],
    };
    let context: Type = parse_quote!(Context);
    let specs = imports.resolved_specs_for(&context).unwrap();

    let aliases: Vec<Option<ItemType>> = vec![
        Some(parse_quote! {
            pub type Amount<Context, T, U> = __Amount<<Context as HasCurrencyType>::Currency, T, U>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Mismatch<Context, T, U, V> = __Mismatch<Context, T, U, V>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Plain<Context, T, U> = __Plain<<Context as HasCurrencyType>::Currency, T, U>;
        }),
        Some(parse_quote! {
            pub type Wrapper<Context, T, U> = __Wrapper<Context, T, U>;
        }),
    ];
    for (item, expected) in types.iter().zip(aliases) {
        assert_eq!(
            context_alias(item, &specs, &names).map(text),
            expected.map(text),
            "the alias of {}",
            item.ident()
        );
    }

    let mut function: ItemFn = parse_quote! {
        fn check(&self, mismatch: Mismatch<u8>, plain: Plain) {}
    };
    RewriteInFunctions { names: &names }.visit_item_fn_mut(&mut function);
    let expected: ItemFn = parse_quote! {
        fn check(&self, mismatch: Mismatch<Self, T, U, u8>, plain: Plain<Self, T, U>) {}
    };
    assert_eq!(text(function), text(expected), "the forms in a function");

    let mut written: WherePredicate = parse_quote!(Vec<Amount>: Clone + From<Wrapper>);
    rewrite_impl_predicate(&mut written, &names);
    let expected: WherePredicate =
        parse_quote!(Vec<Amount<Self, T, U>>: Clone + From<Wrapper<Self, T, U>>);
    assert_eq!(text(written), text(expected), "a predicate the user writes");

    let mut implicit: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("amount"), Value = Self::Amount>
            + HasField<Symbol!("wrapper"), Value = Self::Wrapper>
    };
    rewrite_self_projections(&mut implicit, &names);
    let expected: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("amount"), Value = Amount<Self, T, U>>
            + HasField<Symbol!("wrapper"), Value = Wrapper<Self, T, U>>
    };
    assert_eq!(
        text(implicit),
        text(expected),
        "an implicit argument's bound"
    );
}
