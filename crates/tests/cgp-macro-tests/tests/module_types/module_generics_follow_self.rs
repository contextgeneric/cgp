//! A module type that mentions a `#[generics]` parameter keeps it on its alias and on every form
//! over `Self`.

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
// Handled: `ModuleTypeNames` records the module generics, `context_alias` declares those the type
//   mentions after `Context`, and every form over `Self` names them after `Self`.
// Property: for all module types `X` whose parameters include the module generics `G`, the alias
//   is `X<Context, G, own>`, and each form over `Self` is `X<Self, G, args>`; a type that mentions
//   no module generic keeps `X<Context>` and `X<Self>`.
#[test]
fn module_generics_follow_context_and_self() {
    let items: Vec<Item> = vec![
        parse_quote! { pub struct Amount { pub currency: Currency, pub tag: T } },
        parse_quote! { struct Mismatch<U> { expected: T, other: U } },
        parse_quote! { struct Plain { currency: Currency } },
    ];
    let (types, names) = module_names_with_generics(
        &items,
        &[
            ("Amount", &["Currency", "T"]),
            ("Mismatch", &["T"]),
            ("Plain", &["Currency"]),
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
            type Mismatch<Context, T, U> = __Mismatch<T, U>;
        }),
        Some(parse_quote! {
            #[allow(dead_code)]
            type Plain<Context> = __Plain<<Context as HasCurrencyType>::Currency>;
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
        fn check(&self, mismatch: Mismatch<Self, T, u8>, plain: Plain<Self>) {}
    };
    assert_eq!(text(function), text(expected), "the forms in a function");

    let mut written: WherePredicate = parse_quote!(Vec<Amount>: Clone);
    rewrite_impl_predicate(&mut written, &names);
    let expected: WherePredicate = parse_quote!(Vec<Amount<Self, T>>: Clone);
    assert_eq!(text(written), text(expected), "a predicate the user writes");

    let mut implicit: WherePredicate =
        parse_quote!(Self: HasField<Symbol!("amount"), Value = Self::Amount>);
    rewrite_self_projections(&mut implicit, &names);
    let expected: WherePredicate =
        parse_quote!(Self: HasField<Symbol!("amount"), Value = Amount<Self, T>>);
    assert_eq!(
        text(implicit),
        text(expected),
        "an implicit argument's bound"
    );
}
