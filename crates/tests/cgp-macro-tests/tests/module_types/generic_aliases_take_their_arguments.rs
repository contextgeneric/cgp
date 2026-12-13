//! A generic module alias inlined into a hidden item's body takes the reference's arguments, or its
//! parameters' defaults.

use cgp_macro_core::types::cgp_module::hidden_item;
use syn::{Item, parse_quote};

use super::{module_names, text};

// Property: for all module aliases `A<P = D>` with parameters, a reference `A<X>` in a hidden
//   item's body becomes `A`'s body with `P` replaced by `X`, and a reference `A` without arguments
//   becomes the body with `P` replaced by `D`; the replacement reaches nested positions.
// Inputs: an alias whose own parameter has a default and appears nested in its body, referenced
//   once with an argument and once without; the expected body follows the design report's rule
//   that a module alias becomes its body inside the hidden items, with Rust's meaning of an
//   alias's arguments and defaults.
#[test]
fn generic_alias_takes_the_arguments_or_the_defaults() {
    let items: Vec<Item> = vec![
        parse_quote! { pub type Pair<U = Quantity> = (Currency, Option<U>); },
        parse_quote! { pub struct Holder { pub given: Pair<u8>, pub defaulted: Pair } },
    ];
    let both: &[&str] = &["Currency", "Quantity"];
    let (types, names) = module_names(&items, &[("Pair", both), ("Holder", both)]);

    let expected: Item = parse_quote! {
        #[doc(hidden)]
        pub struct __Holder<Currency, Quantity> {
            pub given: (Currency, Option<u8>),
            pub defaulted: (Currency, Option<Quantity>)
        }
    };

    assert_eq!(
        hidden_item(&types[1], &names).map(text),
        Some(text(expected))
    );
}

// Concern: the inlining replaced only an alias's own type parameters, so an alias with a lifetime
//   or a const of its own left `'b` undeclared (`E0261`) and `M` unbound (`E0425`) in the hidden
//   item, with or without `#[generics]` (probe p52).
// Handled: `substitute_own_params` maps the reference's lifetimes onto the alias's lifetimes and
//   its other arguments, in order, onto the alias's type and const parameters, a const in an
//   expression as itself and in a type position in braces.
// Property: for all module aliases `A<'b, const M: usize = D>`, a reference `A<'l, X>` in a hidden
//   item's body becomes `A`'s body with `'b` replaced by `'l` and `M` by `X`, and `A<'l>` with `M`
//   by `D`, in an array length and in a type argument alike.
// Inputs: an alias with a lifetime and a defaulted const of its own, which names the const in an
//   array length and in another path's argument, referenced with a literal, with a module const
//   `N`, and without the const; the expected body follows Rust's meaning of an alias's arguments
//   and defaults.
#[test]
fn alias_takes_lifetime_and_const_arguments() {
    let items: Vec<Item> = vec![
        parse_quote! { type Cells<'b, const M: usize = 2> = (&'b str, [Currency; M], Grid<M>); },
        parse_quote! {
            pub struct Holder {
                pub given: Cells<'static, 3>,
                pub named: Cells<'a, N>,
                pub defaulted: Cells<'static>,
            }
        },
    ];
    let both: &[&str] = &["Currency", "N"];
    let (types, names) = super::module_names_with_generics(
        &items,
        &[("Cells", both), ("Holder", both)],
        &["'a", "const N: usize"],
    );

    let expected: Item = parse_quote! {
        #[doc(hidden)]
        pub struct __Holder<'a, Currency, const N: usize> {
            pub given: (&'static str, [Currency; 3], Grid<{ 3 }>),
            pub named: (&'a str, [Currency; N], Grid<{ N }>),
            pub defaulted: (&'static str, [Currency; 2], Grid<{ 2 }>)
        }
    };

    assert_eq!(
        hidden_item(&types[1], &names).map(text),
        Some(text(expected))
    );
}

// Concern: the substitution once read a const argument given to an alias's type parameter, which
//   Rust rejects, as a type, which would panic the macro on a literal such as `3` instead of
//   leaving rustc to report the mistake.
// Handled: a const argument reaches a type parameter's place as written.
// Property: for all aliases `A<U>` and const arguments `c`, the hidden item of a reference `A<c>`
//   holds `c` where the body names `U`, and the macro does not panic.
// Inputs: the literal `3` for a type parameter, the smallest const argument that is not a path.
#[test]
fn const_argument_to_a_type_parameter_reaches_rustc() {
    let items: Vec<Item> = vec![
        parse_quote! { pub type Pair<U> = (Currency, Option<U>); },
        parse_quote! { pub struct Holder { pub given: Pair<3> } },
    ];
    let both: &[&str] = &["Currency"];
    let (types, names) = module_names(&items, &[("Pair", both), ("Holder", both)]);

    let expected: Item = parse_quote! {
        #[doc(hidden)]
        pub struct __Holder<Currency> {
            pub given: (Currency, Option<3>)
        }
    };

    assert_eq!(
        hidden_item(&types[1], &names).map(text),
        Some(text(expected))
    );
}
