//! A module type that mentions a `#[generics]` parameter keeps it on its alias and on every form
//! over `Self`, and takes `Context` and `Self` only when it mentions an abstract type.

use cgp_macro_core::types::attributes::{UseTypeAttribute, UseTypeAttributes};
use cgp_macro_core::types::cgp_module::{
    RewriteInFunctions, context_alias, rewrite_impl_predicate, rewrite_self_projections,
};
use syn::visit_mut::VisitMut;
use syn::{Item, ItemFn, ItemType, Type, WherePredicate, parse_quote};

use super::{module_names_with_generics, text};

// Concern: the aliases and the forms over `Self` took `Context` or `Self` alone, so a module type
//   whose parameters include a `#[generics(T)]` parameter got an alias body that names `T` without
//   declaring it, and a private type's form `Mismatch<Self>` and a predicate's `Amount<Self>` left
//   out the alias's `T`; the design report's corner cases give `Amount<Context, T>`.
// Concern: a type that mentions only module generics would get an alias that ignores `Context`,
//   which fails with `E0091` on Rust 1.89 and 1.100.1 (probe p42).
// Handled: `ModuleTypeNames` records the module generics, `context_alias` declares those the type
//   mentions after `Context`, which only a type that mentions an abstract type takes, and every
//   form over `Self` follows the alias's parameters.
// Property: for all module types `X` whose parameters include the module generics `G`, the alias
//   is `X<Context, G, own>`, and each form over `Self` is `X<Self, G, args>`, except that a type
//   whose parameters are all module generics takes neither `Context` nor `Self`; a type that
//   mentions no module generic keeps `X<Context>` and `X<Self>`.
// Inputs: a type that mentions an abstract type and a module generic, a private type that mentions
//   only a module generic and has its own parameter, a private type that mentions only an abstract
//   type, and a `pub` type that mentions only a module generic, in an alias, a function, and both
//   predicate rewrites. The expected forms come from the design report's corner case
//   `Amount<Context, T>` and from probe p42, where rustc rejects an alias that ignores `Context`
//   (`E0091`) and accepts `Wrapper<T>`, not from a run of the code.
#[test]
fn module_generics_follow_context_and_self() {
    let items: Vec<Item> = vec![
        parse_quote! { pub struct Amount { pub currency: Currency, pub tag: T } },
        parse_quote! { struct Mismatch<U> { expected: T, other: U } },
        parse_quote! { struct Plain { currency: Currency } },
        parse_quote! { pub struct Wrapper { pub inner: T } },
    ];
    let (types, names) = module_names_with_generics(
        &items,
        &[
            ("Amount", &["Currency", "T"]),
            ("Mismatch", &["T"]),
            ("Plain", &["Currency"]),
            ("Wrapper", &["T"]),
        ],
        &["T"],
    );

    let imports = UseTypeAttributes {
        attributes: vec![syn::parse_str::<UseTypeAttribute>("HasCurrencyType.Currency").unwrap()],
    };
    let context: Type = parse_quote!(Context);
    let specs = imports.resolved_specs_for(&context).unwrap();

    let aliases: Vec<Option<ItemType>> = vec![
        Some(parse_quote! {
            pub type Amount<Context, T> = __Amount<<Context as HasCurrencyType>::Currency, T>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Mismatch<T, U> = __Mismatch<T, U>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Plain<Context> = __Plain<<Context as HasCurrencyType>::Currency>;
        }),
        Some(parse_quote! {
            pub type Wrapper<T> = __Wrapper<T>;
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
        fn check(&self, mismatch: Mismatch<T, u8>, plain: Plain<Self>) {}
    };
    assert_eq!(text(function), text(expected), "the forms in a function");

    let mut written: WherePredicate = parse_quote!(Vec<Amount>: Clone + From<Wrapper>);
    rewrite_impl_predicate(&mut written, &names);
    let expected: WherePredicate = parse_quote!(Vec<Amount<Self, T>>: Clone + From<Wrapper<T>>);
    assert_eq!(text(written), text(expected), "a predicate the user writes");

    let mut implicit: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("amount"), Value = Self::Amount>
            + HasField<Symbol!("wrapper"), Value = Self::Wrapper>
    };
    rewrite_self_projections(&mut implicit, &names);
    let expected: WherePredicate = parse_quote! {
        Self: HasField<Symbol!("amount"), Value = Amount<Self, T>>
            + HasField<Symbol!("wrapper"), Value = Wrapper<T>>
    };
    assert_eq!(
        text(implicit),
        text(expected),
        "an implicit argument's bound"
    );
}
