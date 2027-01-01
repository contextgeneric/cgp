//! Getters whose return type is an abstract type imported from another component
//! via `#[use_type(HasScalarType.Scalar)]`, so the signatures name it as the
//! bare `Scalar` while the expansion rewrites it to
//! `<Self as HasScalarType>::Scalar`. Both the auto getter and the full getter
//! variant are pinned. The `#[cgp_type]` scaffolding is written plainly here —
//! its expansion is owned by the `abstract_types` concept.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_getter.md,
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_getter.md, and
//! cgp-knowledge-base/cgp/reference/providers/use_type.md.

use cgp::prelude::*;
use cgp_macro_test_util::{snapshot_cgp_auto_getter, snapshot_cgp_getter};

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

// Shows: the owned return reads through `copy_value`, and the impl's bound is unchanged.
snapshot_cgp_auto_getter! {
    #[cgp_auto_getter]
    #[use_type(HasScalarType.Scalar)]
    pub trait AutoRectangleFields {
        fn width(&self) -> Scalar;

        fn height(&self) -> Scalar;
    }

    expand_auto_rectangle_fields(output) {
        insta::assert_snapshot!(output, @"
        pub trait AutoRectangleFields: HasScalarType {
            fn width(&self) -> <Self as HasScalarType>::Scalar;
            fn height(&self) -> <Self as HasScalarType>::Scalar;
        }
        impl<__Context__> AutoRectangleFields for __Context__
        where
            __Context__: HasScalarType,
            __Context__: HasField<
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
        {
            fn width(&self) -> <__Context__ as HasScalarType>::Scalar {
                copy_value(
                    HasField::get_field(
                        self,
                        ::core::marker::PhantomData::<
                            Symbol<
                                5,
                                Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>,
                            >,
                        >,
                    ),
                )
            }
            fn height(&self) -> <__Context__ as HasScalarType>::Scalar {
                copy_value(
                    HasField::get_field(
                        self,
                        ::core::marker::PhantomData::<
                            Symbol<
                                6,
                                Chars<
                                    'h',
                                    Chars<
                                        'e',
                                        Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    ),
                )
            }
        }
        ")
    }
}

// Shows: the owned return reads through `copy_value`, and the impl's bound is unchanged.
snapshot_cgp_getter! {
    #[cgp_getter(RectangleFieldsGetter)]
    #[use_type(HasScalarType.Scalar)]
    pub trait HasRectangleFields {
        fn width(&self) -> Scalar;

        fn height(&self) -> Scalar;
    }

    expand_has_rectangle_fields(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasRectangleFields: HasScalarType {
            fn width(&self) -> <Self as HasScalarType>::Scalar;
            fn height(&self) -> <Self as HasScalarType>::Scalar;
        }
        impl<__Context__> HasRectangleFields for __Context__
        where
            __Context__: HasScalarType,
            __Context__: RectangleFieldsGetter<__Context__>,
        {
            fn width(&self) -> <Self as HasScalarType>::Scalar {
                <__Context__ as RectangleFieldsGetter<__Context__>>::width(self)
            }
            fn height(&self) -> <Self as HasScalarType>::Scalar {
                <__Context__ as RectangleFieldsGetter<__Context__>>::height(self)
            }
        }
        ///Provider trait for [`HasRectangleFields`]. A provider imports this trait's component key, [`RectangleFieldsGetterComponent`], beside it.
        pub trait RectangleFieldsGetter<
            __Context__,
        >: IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>
        where
            __Context__: HasScalarType,
        {
            fn width(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar;
            fn height(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar;
        }
        impl<__Provider__, __Context__> RectangleFieldsGetter<__Context__> for __Provider__
        where
            __Context__: HasScalarType,
            __Provider__: DelegateComponent<RectangleFieldsGetterComponent>
                + IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>,
            <__Provider__ as DelegateComponent<
                RectangleFieldsGetterComponent,
            >>::Delegate: RectangleFieldsGetter<__Context__>,
        {
            fn width(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <<__Provider__ as DelegateComponent<
                    RectangleFieldsGetterComponent,
                >>::Delegate as RectangleFieldsGetter<__Context__>>::width(__context__)
            }
            fn height(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <<__Provider__ as DelegateComponent<
                    RectangleFieldsGetterComponent,
                >>::Delegate as RectangleFieldsGetter<__Context__>>::height(__context__)
            }
        }
        ///Component marker for [`HasRectangleFields`].
        pub struct RectangleFieldsGetterComponent;
        impl<__Context__> RectangleFieldsGetter<__Context__> for UseContext
        where
            __Context__: HasScalarType,
            __Context__: HasRectangleFields,
        {
            fn width(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <__Context__ as HasRectangleFields>::width(__context__)
            }
            fn height(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <__Context__ as HasRectangleFields>::height(__context__)
            }
        }
        impl<__Context__> IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>
        for UseContext
        where
            __Context__: HasScalarType,
            __Context__: HasRectangleFields,
        {}
        impl<__Context__, __Components__, __Path__> RectangleFieldsGetter<__Context__>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasScalarType,
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: RectangleFieldsGetter<__Context__>,
        {
            fn width(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as RectangleFieldsGetter<__Context__>>::width(__context__)
            }
            fn height(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                <<__Components__ as DelegateComponent<
                    __Path__,
                >>::Delegate as RectangleFieldsGetter<__Context__>>::height(__context__)
            }
        }
        impl<
            __Context__,
            __Components__,
            __Path__,
        > IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>
        for RedirectLookup<__Components__, __Path__>
        where
            __Context__: HasScalarType,
            __Components__: DelegateComponent<__Path__>,
            <__Components__ as DelegateComponent<
                __Path__,
            >>::Delegate: IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>
                + RectangleFieldsGetter<__Context__>,
        {}
        impl<__Context__> RectangleFieldsGetter<__Context__> for UseFields
        where
            __Context__: HasScalarType,
            __Context__: HasField<
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
        {
            fn width(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                copy_value(
                    HasField::get_field(
                        __context__,
                        ::core::marker::PhantomData::<
                            Symbol<
                                5,
                                Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>,
                            >,
                        >,
                    ),
                )
            }
            fn height(__context__: &__Context__) -> <__Context__ as HasScalarType>::Scalar {
                copy_value(
                    HasField::get_field(
                        __context__,
                        ::core::marker::PhantomData::<
                            Symbol<
                                6,
                                Chars<
                                    'h',
                                    Chars<
                                        'e',
                                        Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    ),
                )
            }
        }
        impl<__Context__> IsProviderFor<RectangleFieldsGetterComponent, __Context__, ()>
        for UseFields
        where
            __Context__: HasScalarType,
            __Context__: HasField<
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = <__Context__ as HasScalarType>::Scalar,
            >,
        {}
        ")
    }
}
