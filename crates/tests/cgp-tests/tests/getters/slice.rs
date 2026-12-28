//! `#[cgp_getter]` returning `&[u8]`: the getter reads any field whose type is
//! `AsRef<[u8]> + 'static` (e.g. `Vec<u8>`) and calls `.as_ref()`, so an owned
//! byte buffer is exposed as a slice. The context binds the source field via
//! `UseField`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md and
//! cgp-knowledge-base/cgp/reference/providers/use_field.md.

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_getter;

snapshot_cgp_getter! {
    #[cgp_getter]
    pub trait HasFoo {
        fn foo(&self) -> &[u8];
    }

    expand_has_foo(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasFoo {
            fn foo(&self) -> &[u8];
        }
        impl<__Context__> HasFoo for __Context__
        where
            __Context__: FooGetter<__Context__>,
        {
            fn foo(&self) -> &[u8] {
                <__Context__ as FooGetter<__Context__>>::foo(self)
            }
        }
        ///Provider trait for [`HasFoo`]. A provider imports this trait's component key, [`FooGetterComponent`], beside it.
        pub trait FooGetter<__Context__>: IsProviderFor<FooGetterComponent, __Context__, ()> {
            fn foo(__context__: &__Context__) -> &[u8];
        }
        impl<__Provider__, __Context__> FooGetter<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<FooGetterComponent>
                + IsProviderFor<FooGetterComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                FooGetterComponent,
            >>::Delegate: FooGetter<__Context__>,
        {
            fn foo(__context__: &__Context__) -> &[u8] {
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
            fn foo(__context__: &__Context__) -> &[u8] {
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
            fn foo(__context__: &__Context__) -> &[u8] {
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
                Value: ::core::convert::AsRef<[u8]>,
            >,
        {
            fn foo(__context__: &__Context__) -> &[u8] {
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
        impl<__Context__> IsProviderFor<FooGetterComponent, __Context__, ()> for UseFields
        where
            __Context__: HasField<
                Symbol<3, Chars<'f', Chars<'o', Chars<'o', Nil>>>>,
                Value: ::core::convert::AsRef<[u8]>,
            >,
        {}
        impl<__Context__, __Tag__> FooGetter<__Context__> for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value: ::core::convert::AsRef<[u8]>>,
            __Tag__: 'static,
        {
            fn foo(__context__: &__Context__) -> &[u8] {
                ::core::convert::AsRef::as_ref(
                    HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>),
                )
            }
        }
        impl<__Context__, __Tag__> IsProviderFor<FooGetterComponent, __Context__, ()>
        for UseField<__Tag__>
        where
            __Context__: HasField<__Tag__, Value: ::core::convert::AsRef<[u8]>>,
            __Tag__: 'static,
        {}
        impl<__Context__, __Provider__> FooGetter<__Context__> for WithProvider<__Provider__>
        where
            __Provider__: FieldGetter<
                __Context__,
                FooGetterComponent,
                Value: ::core::convert::AsRef<[u8]>,
            >,
            __Provider__: 'static,
        {
            fn foo(__context__: &__Context__) -> &[u8] {
                ::core::convert::AsRef::as_ref(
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
            __Provider__: FieldGetter<
                __Context__,
                FooGetterComponent,
                Value: ::core::convert::AsRef<[u8]>,
            >,
            __Provider__: 'static,
        {}
        ")
    }
}

#[derive(HasField)]
pub struct App {
    pub bar: Vec<u8>,
}

delegate_components! {
    App {
        FooGetterComponent: UseField<Symbol!("bar")>,
    }
}

#[test]
pub fn test_slice_getter() {
    let context = App { bar: vec![1, 2, 3] };

    assert_eq!(context.foo(), &[1, 2, 3]);
}
