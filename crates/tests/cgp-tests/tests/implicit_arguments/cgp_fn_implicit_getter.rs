//! The expansion of an owned `#[implicit(G)]` argument through `CloneField`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::CloneField;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: the getter's predicate names `ValueGetter` for an owned argument, and the
// binding calls `get_value` without a conversion.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn greeting(&self, #[implicit(CloneField)] name: String) -> String {
        format!("Hello, {name}!")
    }

    expand_greeting(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `greeting` operation.
        pub trait Greeting {
            ///The `greeting` operation.
            fn greeting(&self) -> String;
        }
        impl<__Context__> Greeting for __Context__
        where
            CloneField: ValueGetter<
                Self,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
        {
            fn greeting(&self) -> String {
                let name: String = <CloneField as ValueGetter<
                    Self,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_value(self, ::core::marker::PhantomData);
                format!("Hello, {name}!")
            }
        }
        "#);
    }
}
