//! `#[cgp_getter]` returning `MRef<'_, String>` (an owned-or-borrowed value):
//! the getter reads a `String` field and wraps the borrow in `MRef::Ref`. The
//! context binds the source field via `UseField`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md and
//! cgp-knowledge-base/cgp/reference/providers/use_field.md.

use cgp::core::field::impls::UseField;
use cgp::core::field::types::MRef;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_getter;

snapshot_cgp_getter! {
    #[cgp_getter]
    pub trait HasFoo {
        fn foo(&self) -> MRef<'_, String>;
    }

    expand_has_foo(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasFoo {
            fn foo(&self) -> MRef<'_, String>;
        }
        impl<__Context__> HasFoo for __Context__
        where
            __Context__: FooGetter<__Context__>,
        {
            fn foo(&self) -> MRef<'_, String> {
                <__Context__ as FooGetter<__Context__>>::foo(self)
            }
        }
        ///Provider trait for [`HasFoo`]. A provider imports this trait's component key, [`FooGetterComponent`], beside it.
        pub trait FooGetter<__Context__>: IsProviderFor<FooGetterComponent, __Context__, ()> {
            fn foo(__context__: &__Context__) -> MRef<'_, String>;
        }
        impl<__Provider__, __Context__> FooGetter<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<FooGetterComponent>
                + IsProviderFor<FooGetterComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                FooGetterComponent,
            >>::Delegate: FooGetter<__Context__>,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                <<__Provider__ as DelegateComponent<
                    FooGetterComponent,
                >>::Delegate as FooGetter<__Context__>>::foo(__context__)
            }
        }
        ///Component marker for [`HasFoo`].
        pub struct FooGetterComponent;
        impl<__Context__> FooGetter<__Context__> for UseContext
        where
            __Context__: HasFoo,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                <__Context__ as HasFoo>::foo(__context__)
            }
        }
        impl<__Context__> IsProviderFor<FooGetterComponent, __Context__, ()> for UseContext
        where
            __Context__: HasFoo,
        {}
        impl<__Context__, __Components__, __Path__> FooGetter<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<__Path__>>::Delegate: FooGetter<__Context__>,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as FooGetter<__Context__>>::foo(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<FooGetterComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<FooGetterComponent, __Context__, ()>
                + FooGetter<__Context__>,
        {}
        impl<__Context__> FooGetter<__Context__> for UseFields
        where
            __Context__: HasField<
                Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                Value = String,
            >,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                MRef::Ref(
                    HasField::get_field(
                        __context__,
                        ::core::marker::PhantomData::<
                            Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                        >,
                    ),
                )
            }
        }
        impl<__Context__> IsProviderFor<FooGetterComponent, __Context__, ()> for UseFields
        where
            __Context__: HasField<
                Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                Value = String,
            >,
        {}
        impl<__Context__, __Tag__> FooGetter<__Context__> for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value = String>,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                MRef::Ref(
                    HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
                )
            }
        }
        impl<__Context__, __Tag__> IsProviderFor<FooGetterComponent, __Context__, ()>
        for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value = String>,
        {}
        impl<__Context__, __Provider__> FooGetter<__Context__> for WithProvider<__Provider__>
        where
            __Provider__: FieldGetter<__Context__, FooGetterComponent, Value = String>,
        {
            fn foo(__context__: &__Context__) -> MRef<'_, String> {
                MRef::Ref(
                    __Provider__::get_field(
                        __context__,
                        ::core::marker::PhantomData::<FooGetterComponent>,
                    ),
                )
            }
        }
        impl<__Context__, __Provider__> IsProviderFor<FooGetterComponent, __Context__, ()>
        for WithProvider<__Provider__>
        where
            __Provider__: FieldGetter<__Context__, FooGetterComponent, Value = String>,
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
        FooGetterComponent: UseField<Symbol!("bar")>,
    }
}

#[test]
pub fn test_mref_getter() {
    let context = App { bar: "foo".into() };

    assert_eq!(context.foo().as_ref(), "foo");
}
