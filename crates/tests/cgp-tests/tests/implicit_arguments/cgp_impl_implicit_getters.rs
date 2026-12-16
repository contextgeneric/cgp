//! A `#[cgp_impl]` provider combining bare and named implicit reads, and reading
//! the same field twice, to pin predicate de-duplication.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::{CloneField, UseField};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_impl;

#[cgp_component(Reader)]
pub trait CanRead {
    fn owned(&self) -> String;
    fn borrowed(&self) -> usize;
    fn named(&self) -> String;
    fn repeated(&self) -> String;
}

// Shows: a block whose methods read one field bare, as `&T`, and through a getter
// keeps one `HasField`, one `CopyField: ValueGetter`, and one `CloneField: ValueGetter`
// predicate; a second identical bare owned read does not add a predicate.
snapshot_cgp_impl! {
    #[cgp_impl(new ReadFromFields)]
    impl Reader {
        fn owned(&self, #[implicit] name: String) -> String {
            name
        }
        fn borrowed(&self, #[implicit] name: &String) -> usize {
            name.len()
        }
        fn named(&self, #[implicit(CloneField<UseField<Symbol!("first_name")>>)] name: String) -> String {
            name
        }
        fn repeated(&self, #[implicit] name: String) -> String {
            name
        }
    }

    expand_read_from_fields(output) {
        insta::assert_snapshot!(output, @r#"
        impl<__Context__> Reader<__Context__> for ReadFromFields
        where
            __Context__: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
            CopyField: ValueGetter<
                __Context__,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
            CloneField<
                UseField<Symbol!("first_name")>,
            >: ValueGetter<
                __Context__,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
        {
            fn owned(__context__: &__Context__) -> String {
                let name: String = <CopyField as ValueGetter<
                    __Context__,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_value(__context__, ::core::marker::PhantomData);
                name
            }
            fn borrowed(__context__: &__Context__) -> usize {
                let name: &String = HasField::get_field(
                    __context__,
                    ::core::marker::PhantomData::<
                        Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                    >,
                );
                name.len()
            }
            fn named(__context__: &__Context__) -> String {
                let name: String = <CloneField<
                    UseField<Symbol!("first_name")>,
                > as ValueGetter<
                    __Context__,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_value(__context__, ::core::marker::PhantomData);
                name
            }
            fn repeated(__context__: &__Context__) -> String {
                let name: String = <CopyField as ValueGetter<
                    __Context__,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_value(__context__, ::core::marker::PhantomData);
                name
            }
        }
        impl<__Context__> IsProviderFor<ReaderComponent, __Context__, ()> for ReadFromFields
        where
            __Context__: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
            CopyField: ValueGetter<
                __Context__,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
            CloneField<
                UseField<Symbol!("first_name")>,
            >: ValueGetter<
                __Context__,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
        {}
        ///Provider `ReadFromFields` for [`Reader`].
        pub struct ReadFromFields;
        "#);
    }
}
