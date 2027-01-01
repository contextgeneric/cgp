//! `#[cgp_getter]` with a self-referential associated-type bound
//! (`Name: Display`) and the source field bound by wiring to a differently-named
//! field: `Person::name()` reads the `first_name` field via
//! `UseField<Symbol!("first_name")>`.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md and
//! cgp-knowledge-base/cgp/reference/providers/use_field.md.

use core::fmt::Display;

use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_getter;

snapshot_cgp_getter! {
    #[cgp_getter]
    pub trait HasName {
        type Name: Display;

        fn name(&self) -> &Self::Name;
    }

    expand_has_name(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasName {
            type Name: Display;
            fn name(&self) -> &Self::Name;
        }
        impl<__Context__> HasName for __Context__
        where
            __Context__: NameGetter<__Context__>,
        {
            type Name = <__Context__ as NameGetter<__Context__>>::Name;
            fn name(&self) -> &Self::Name {
                <__Context__ as NameGetter<__Context__>>::name(self)
            }
        }
        ///Provider trait for [`HasName`]. A provider imports this trait's component key, [`NameGetterComponent`], beside it.
        pub trait NameGetter<__Context__>: IsProviderFor<NameGetterComponent, __Context__, ()> {
            type Name: Display;
            fn name(__context__: &__Context__) -> &Self::Name;
        }
        impl<__Provider__, __Context__> NameGetter<__Context__> for __Provider__
        where
            __Provider__: DelegateComponent<NameGetterComponent>
                + IsProviderFor<NameGetterComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                NameGetterComponent,
            >>::Delegate: NameGetter<__Context__>,
        {
            type Name = <<__Provider__ as DelegateComponent<
                NameGetterComponent,
            >>::Delegate as NameGetter<__Context__>>::Name;
            fn name(__context__: &__Context__) -> &Self::Name {
                <<__Provider__ as DelegateComponent<
                    NameGetterComponent,
                >>::Delegate as NameGetter<__Context__>>::name(__context__)
            }
        }
        ///Component marker for [`HasName`].
        pub struct NameGetterComponent;
        impl<__Context__> NameGetter<__Context__> for UseContext
        where
            __Context__: HasName,
        {
            type Name = <__Context__ as HasName>::Name;
            fn name(__context__: &__Context__) -> &Self::Name {
                <__Context__ as HasName>::name(__context__)
            }
        }
        impl<__Context__> IsProviderFor<NameGetterComponent, __Context__, ()> for UseContext
        where
            __Context__: HasName,
        {}
        impl<__Context__, __Components__, __Path__> NameGetter<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<__Path__>>::Delegate: NameGetter<__Context__>,
        {
            type Name = <<__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate as NameGetter<__Context__>>::Name;
            fn name(__context__: &__Context__) -> &Self::Name {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as NameGetter<__Context__>>::name(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<NameGetterComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<NameGetterComponent, __Context__, ()>
                + NameGetter<__Context__>,
        {}
        impl<__Context__, __Type__> NameGetter<__Context__> for UseFields
        where
            __Type__: Display,
            __Context__: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = __Type__,
            >,
        {
            type Name = __Type__;
            fn name(__context__: &__Context__) -> &Self::Name {
                HasField::get_field(
                    __context__,
                    ::core::marker::PhantomData::<
                        Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                    >,
                )
            }
        }
        impl<__Context__, __Type__> IsProviderFor<NameGetterComponent, __Context__, ()>
        for UseFields
        where
            __Type__: Display,
            __Context__: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = __Type__,
            >,
        {}
        impl<__Context__, __Type__, __Tag__> NameGetter<__Context__> for UseField<__Tag__>
        where
            __Type__: Display,
            __Context__: HasField<__Tag__, Value = __Type__>,
        {
            type Name = __Type__;
            fn name(__context__: &__Context__) -> &Self::Name {
                HasField::get_field(__context__, ::core::marker::PhantomData::<__Tag__>)
            }
        }
        impl<__Context__, __Type__, __Tag__> IsProviderFor<NameGetterComponent, __Context__, ()>
        for UseField<__Tag__>
        where
            __Type__: Display,
            __Context__: HasField<__Tag__, Value = __Type__>,
        {}
        impl<__Context__, __Type__, __Provider__> NameGetter<__Context__>
        for WithProvider<__Provider__>
        where
            __Type__: Display,
            __Provider__: FieldGetter<__Context__, NameGetterComponent, Value = __Type__>,
        {
            type Name = __Type__;
            fn name(__context__: &__Context__) -> &Self::Name {
                __Provider__::get_field(
                    __context__,
                    ::core::marker::PhantomData::<NameGetterComponent>,
                )
            }
        }
        impl<
            __Context__,
            __Type__,
            __Provider__,
        > IsProviderFor<NameGetterComponent, __Context__, ()> for WithProvider<__Provider__>
        where
            __Type__: Display,
            __Provider__: FieldGetter<__Context__, NameGetterComponent, Value = __Type__>,
        {}
        ")
    }
}

#[derive(HasField)]
pub struct Person {
    pub first_name: String,
}

delegate_components! {
    Person {
        NameGetterComponent:
            UseField<Symbol!("first_name")>,
    }
}

pub trait CheckHasName: HasName<Name = String> {}
impl CheckHasName for Person {}
