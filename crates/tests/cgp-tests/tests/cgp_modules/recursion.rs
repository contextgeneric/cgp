//! A module's functions call themselves and each other recursively: a public function that
//! recurses directly, a public and a private function that recurse through each other across the
//! two traits, a generic module's function over its `#[generics]` parameter, a function over a
//! recursive module type, and `async fn`s under `#[async_trait]`, which recurse through `Box::pin`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_module.md.

use cgp::prelude::*;

#[cgp_module]
pub mod counts {
    /// The product of the numbers from 1 to `n`, by direct recursion.
    pub fn factorial(&self, n: u64) -> u64 {
        if n == 0 { 1 } else { n * self.factorial(n - 1) }
    }

    /// Whether `n` is even, through the private `is_odd`.
    pub fn is_even(&self, n: u32) -> bool {
        if n == 0 { true } else { self.is_odd(n - 1) }
    }

    fn is_odd(&self, n: u32) -> bool {
        if n == 0 { false } else { self.is_even(n - 1) }
    }
}

#[cgp_module]
#[generics(T: Clone)]
pub mod repeats {
    /// `n` copies of `value`, by direct recursion over the module's parameter.
    pub fn repeat(&self, value: T, n: usize) -> Vec<T> {
        if n == 0 {
            Vec::new()
        } else {
            let mut rest = self.repeat(value.clone(), n - 1);
            rest.push(value);
            rest
        }
    }
}

#[cgp_type]
pub trait HasItemType {
    type Item;
}

#[cgp_module]
#[use_type(HasItemType.Item)]
pub mod lists {
    use super::HasItemType;

    /// A list of the context's items, a module type that names itself.
    pub enum List {
        Nil,
        Cons(Item, Box<List>),
    }

    /// The empty list.
    pub fn empty() -> List {
        List::Nil
    }

    /// `list` with `item` in front.
    pub fn push(item: Item, list: List) -> List {
        List::Cons(item, Box::new(list))
    }

    /// The number of items in `list`, by recursion over its tail.
    pub fn len(&self, list: &List) -> usize {
        match list {
            List::Nil => 0,
            List::Cons(_, rest) => 1 + self.len(rest),
        }
    }
}

#[cgp_module]
#[async_trait]
pub mod sums {
    use cgp::prelude::async_trait;

    /// The sum of the numbers from 1 to `n`, by direct recursion through `Box::pin`.
    pub async fn sum_to(&self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            n + Box::pin(self.sum_to(n - 1)).await
        }
    }

    /// Whether `n` is even, through the private `odd_async`.
    pub async fn even_async(&self, n: u32) -> bool {
        if n == 0 {
            true
        } else {
            Box::pin(self.odd_async(n - 1)).await
        }
    }

    async fn odd_async(&self, n: u32) -> bool {
        if n == 0 {
            false
        } else {
            Box::pin(self.even_async(n - 1)).await
        }
    }
}

/// A context without fields, which every module applies to.
pub struct App;

delegate_components! {
    App {
        ItemTypeProviderComponent: UseType<u8>,
    }
}

// Property: for all n <= 20, `factorial(n)` is the product of 1..=n, which the test computes with
//   `Iterator::product`.
// Relies on: the blanket impl of the module trait, whose method calls itself through `self`.
// Reaches: `n = 0` returns from the base case alone, and every larger `n` recurses `n` times; 20 is
//   the largest `n` whose factorial fits a `u64`.
#[test]
fn factorial_recurses_directly() {
    for n in 0..=20u64 {
        assert_eq!(App.factorial(n), (1..=n).product::<u64>(), "factorial({n})");
    }
}

// Property: for all n < 32, `is_even(n) == (n % 2 == 0)`.
// Relies on: the private trait's supertrait `Counts` and the shared `where` clause, so the private
//   `is_odd` calls the public `is_even` and back.
// Reaches: every `n >= 1` alternates between the two traits' methods `n` times before a base case,
//   and an odd `n` ends in `is_odd`'s base case, an even one in `is_even`'s; the bound is a small
//   domain that holds both parities at every depth up to 31.
#[test]
fn even_and_odd_recurse_across_the_private_trait() {
    for n in 0..32u32 {
        assert_eq!(App.is_even(n), n % 2 == 0, "is_even({n})");
    }
}

// Property: for all n <= 4 and values of two types, `repeat(v, n)` holds `n` copies of `v`, as
//   `vec![v; n]` does.
// Relies on: `#[generics]` on both traits and both impls, so the recursive call names the same
//   `Repeats<T>` instance.
// Reaches: `T = u8` and `T = String` take two instances of the module trait, each recursing `n`
//   times; `n = 0` reaches the base case alone, and the bound keeps the domain small.
#[test]
fn repeat_recurses_in_a_generic_module() {
    for n in 0..=4usize {
        assert_eq!(App.repeat(7u8, n), vec![7u8; n], "repeat(7, {n})");
        assert_eq!(
            App.repeat("a".to_owned(), n),
            vec!["a".to_owned(); n],
            "repeat(\"a\", {n})"
        );
    }
}

// Property: for all k <= 5, the list of k items pushed onto `empty()` has `len` k.
// Relies on: the rewrite of `List` to `Self::List` in `len`'s signature and to the hidden `__List`
//   in its patterns, which `cgp-macro-tests`' `module_types` target checks, and the hidden item's
//   recursive `Box<__List<Item>>` field, whose parameters the inference closes over the cycle.
// Reaches: `len` matches the hidden item's variants and recurses on the boxed tail, `k` times
//   before `Nil`; `k = 0` matches `Nil` alone, and the bound keeps the domain small.
#[test]
fn len_recurses_over_a_recursive_module_type() {
    for k in 0..=5u8 {
        let mut list = App::empty();
        for item in 0..k {
            list = App::push(item, list);
        }
        assert_eq!(App.len(&list), usize::from(k), "len of {k} items");
    }
}

// Concern: an `async fn` that awaits its own future directly would hold that future in its own
//   state, an infinitely sized type, which rustc rejects with `E0733` ("recursion in an async fn
//   requires boxing"), as probe p54 found for a module function under `#[async_trait]`, directly
//   and across the private trait.
// Handled: each recursive call is boxed with `Box::pin`, so the future holds a pointer to the next.
// Property: for all n <= 50, `sum_to(n) == n * (n + 1) / 2`.
// Relies on: `#[async_trait]`'s rewrite of each `async fn`, which the `async_and_send` target
//   covers.
// Reaches: every `n >= 1` awaits `n` nested boxed futures before the base case; the bound keeps the
//   domain small, with one boxed future per level.
#[test]
fn async_sum_recurses_through_box_pin() {
    for n in 0..=50u64 {
        assert_eq!(
            futures::executor::block_on(App.sum_to(n)),
            n * (n + 1) / 2,
            "sum_to({n})"
        );
    }
}

// Property: for all n < 32, `even_async(n) == (n % 2 == 0)`.
// Relies on: `#[async_trait]` on both traits and both impls, and the private trait's supertrait.
// Reaches: every `n >= 1` alternates between the public and the private `async fn`, each call
//   boxed, before a base case; the bound holds both parities at every depth up to 31, as the
//   synchronous pair's test does.
#[test]
fn async_even_and_odd_recurse_across_the_private_trait() {
    for n in 0..32u32 {
        assert_eq!(
            futures::executor::block_on(App.even_async(n)),
            n % 2 == 0,
            "even_async({n})"
        );
    }
}
