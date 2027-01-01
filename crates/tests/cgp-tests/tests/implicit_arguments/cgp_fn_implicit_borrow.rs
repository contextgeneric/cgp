//! The expansion of a borrowed `#[implicit(G)]` argument through `UseField`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: the getter's predicate names `FieldGetter` for a `&T`, and the binding
// calls `get_field` without a conversion.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn first_name_len(
        &self,
        #[implicit(UseField<Symbol!("first_name")>)] name: &String,
    ) -> usize {
        name.len()
    }

    expand_first_name_len(output) {
        insta::assert_snapshot!(output, @r#"
        ///The trait for the `first_name_len` operation.
        pub trait FirstNameLen {
            ///The `first_name_len` operation.
            fn first_name_len(&self) -> usize;
        }
        impl<__Context__> FirstNameLen for __Context__
        where
            UseField<
                Symbol!("first_name"),
            >: FieldGetter<
                Self,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
        {
            fn first_name_len(&self) -> usize {
                let name: &String = <UseField<
                    Symbol!("first_name"),
                > as FieldGetter<
                    Self,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_field(self, ::core::marker::PhantomData);
                name.len()
            }
        }
        "#);
    }
}
