//! `ReplaceSelfTypeVisitor` over a context of each kind of type that an impl can name.

use cgp_macro_core::visitors::ReplaceSelfTypeVisitor;
use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::visit_mut::VisitMut;
use syn::{Block, Type, parse_quote};

fn replace(context: &Type, mut block: Block) -> String {
    ReplaceSelfTypeVisitor {
        replaced_type: context,
        skip_assoc_items: &vec![parse_quote!(Own)],
    }
    .visit_block_mut(&mut block);

    block.to_token_stream().to_string()
}

/// The contexts, each with the tokens that name it before a `::`.
fn contexts() -> Vec<(Type, TokenStream)> {
    // A `$t:ty` fragment of a `macro_rules!` macro arrives in an invisible group.
    let group = |ty: Type| {
        Type::Group(syn::TypeGroup {
            group_token: Default::default(),
            elem: Box::new(ty),
        })
    };

    let projection: Type = parse_quote!(<App as HasFoo>::Foo);

    vec![
        (parse_quote!(App), quote!(App)),
        (parse_quote!(some::App), quote!(some::App)),
        (parse_quote!(Vec<T>), quote!(Vec::<T>)),
        (parse_quote!((App)), quote!(App)),
        (group(parse_quote!(App)), quote!(App)),
        (group(parse_quote!(Vec<T>)), quote!(Vec::<T>)),
        (parse_quote!((u8, u8)), quote!(<(u8, u8)>)),
        (parse_quote!([u8; 2]), quote!(<[u8; 2]>)),
        (parse_quote!([u8]), quote!(<[u8]>)),
        (parse_quote!(&'a T), quote!(<&'a T>)),
        (parse_quote!(*const T), quote!(<*const T>)),
        (parse_quote!(fn(u8) -> u8), quote!(<fn(u8) -> u8>)),
        (parse_quote!(dyn Trait), quote!(<dyn Trait>)),
        (parse_quote!((dyn Trait + Send)), quote!(<dyn Trait + Send>)),
        (projection.clone(), quote!(<#projection>)),
        (parse_quote!(Struct!(u8)), quote!(<Struct!(u8)>)),
    ]
}

// Property: for all contexts `C`, a path `Self::f` becomes `f` of `C`, in an expression and in the
//   body of a macro alike.
#[test]
fn a_path_through_self_names_the_context() {
    for (context, named) in contexts() {
        let block = parse_quote!({
            Self::f(Self::K);
            m!(Self::f(Self::K));
        });

        assert_eq!(
            replace(&context, block),
            quote!({
                #named::f(#named::K);
                m!(#named::f(#named::K));
            })
            .to_string(),
        );
    }
}

// Property: for all contexts, the only `Self` left is the one of an own item of the block, whose
//   `Self` is the provider.
#[test]
fn no_self_is_left_but_of_own_items() {
    for (context, _) in contexts() {
        let block = parse_quote!({
            let items: Vec<Self> = Vec::<Self>::new();
            <Self>::f::<Self>();
            <Self as Trait<Self::Item>>::K;
            m!(Self, Vec<Self>, [Self::K], <Self as Trait>::K);
        });

        assert!(!replace(&context, block).contains("Self"));
        assert_eq!(
            replace(
                &context,
                parse_quote!({
                    Self::Own;
                    m!(Self::Own);
                })
            ),
            quote!({
                Self::Own;
                m!(Self::Own);
            })
            .to_string(),
        );
    }
}
