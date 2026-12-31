//! `#[cgp_getter(GetString)]` overrides the generated provider name to
//! `GetString` (and the component to `GetStringComponent`), while the consumer
//! trait `HasFoo` and its `&str` return shorthand are unchanged.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md and
//! cgp-knowledge-base/cgp/reference/providers/use_field.md.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_getter;

snapshot_cgp_getter! {
    #[cgp_getter(GetString)]
    pub trait HasFoo {
        fn foo(&self) -> &str;
    }

    expand_has_foo(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasFoo {
            fn foo(&self) -> &str;
        }
        impl<__Context__> HasFoo for __Context__
        where
            __Context__: GetString<__Context__>,
        {
            fn foo(&self) -> &str {
                <__Context__ as GetString<__Context__>>::foo(self)
            }
        }
        ///Provider trait for [`HasFoo`]. A provider imports this trait's component key, [`GetStringComponent`], beside it.
        pub trait GetString<__Context__>: IsProviderFor<GetStringComponent, __Context__, ()> {
            fn foo(__context__: &__Context__) -> &str;
        }
        impl<__Provider__, __Context__> GetString<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<GetStringComponent>
                + IsProviderFor<GetStringComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                GetStringComponent,
            >>::Delegate: GetString<__Context__>,
        {
            fn foo(__context__: &__Context__) -> &str {
                <<__Provider__ as DelegateComponent<
                    GetStringComponent,
                >>::Delegate as GetString<__Context__>>::foo(__context__)
            }
        }
        ///Component marker for [`HasFoo`].
        pub struct GetStringComponent;
        impl<__Context__> GetString<__Context__> for UseContext
        where
            __Context__: HasFoo,
        {
            fn foo(__context__: &__Context__) -> &str {
                <__Context__ as HasFoo>::foo(__context__)
            }
        }
        impl<__Context__> IsProviderFor<GetStringComponent, __Context__, ()> for UseContext
        where
            __Context__: HasFoo,
        {}
        impl<__Context__, __Components__, __Path__> GetString<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<__Path__>>::Delegate: GetString<__Context__>,
        {
            fn foo(__context__: &__Context__) -> &str {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as GetString<__Context__>>::foo(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<GetStringComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<GetStringComponent, __Context__, ()>
                + GetString<__Context__>,
        {}
        impl<__Context__> GetString<__Context__> for UseFields
        where
            __Context__: HasField<
                Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                Value = String,
            >,
        {
            fn foo(__context__: &__Context__) -> &str {
                ::core::convert::AsRef::as_ref(
                    HasField::get_field(
                        __context__,
                        ::core::marker::PhantomData::<
                            Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                        >,
                    ),
                )
            }
        }
        impl<__Context__> IsProviderFor<GetStringComponent, __Context__, ()> for UseFields
        where
            __Context__: HasField<
                Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                Value = String,
            >,
        {}
        impl<__Context__, __Tag__> GetString<__Context__> for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value = String>,
        {
            fn foo(__context__: &__Context__) -> &str {
                ::core::convert::AsRef::as_ref(
                    HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
                )
            }
        }
        impl<__Context__, __Tag__> IsProviderFor<GetStringComponent, __Context__, ()>
        for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value = String>,
        {}
        impl<__Context__, __Provider__> GetString<__Context__> for WithProvider<__Provider__>
        where
            __Provider__: FieldGetter<__Context__, GetStringComponent, Value = String>,
        {
            fn foo(__context__: &__Context__) -> &str {
                ::core::convert::AsRef::as_ref(
                    __Provider__::get_field(
                        __context__,
                        ::core::marker::PhantomData::<GetStringComponent>,
                    ),
                )
            }
        }
        impl<__Context__, __Provider__> IsProviderFor<GetStringComponent, __Context__, ()>
        for WithProvider<__Provider__>
        where
            __Provider__: FieldGetter<__Context__, GetStringComponent, Value = String>,
        {}
        ")
    }
}

#[derive(HasField)]
pub struct App {
    pub bar: String,
}

delegate_components! {
    App {
        GetStringComponent: UseField<Symbol!("bar")>,
    }
}

#[test]
pub fn test_string_getter_with_custom_name() {
    let context = App {
        bar: "abc".to_owned(),
    };

    assert_eq!(context.foo(), "abc");
}
