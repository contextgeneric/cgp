use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

use crate::exports::{Cons, Either, Nil, Void};

/// Folds types into a product, as `Cons<A, Cons<B, Nil>>`.
pub fn cons_type<I>(items: I) -> TokenStream
where
    I: IntoIterator<Item: ToTokens, IntoIter: DoubleEndedIterator>,
{
    items
        .into_iter()
        .rfold(quote!(#Nil), |rest, item| quote!(#Cons< #item, #rest >))
}

/// Folds values, or the patterns of values, into a product, as `Cons(a, Cons(b, Nil))`.
pub fn cons_expr<I>(items: I) -> TokenStream
where
    I: IntoIterator<Item: ToTokens, IntoIter: DoubleEndedIterator>,
{
    items
        .into_iter()
        .rfold(quote!(#Nil), |rest, item| quote!(#Cons( #item, #rest )))
}

/// Folds types into a sum, as `Either<A, Either<B, Void>>`.
pub fn either_type<I>(items: I) -> TokenStream
where
    I: IntoIterator<Item: ToTokens, IntoIter: DoubleEndedIterator>,
{
    items
        .into_iter()
        .rfold(quote!(#Void), |rest, item| quote!(#Either< #item, #rest >))
}
