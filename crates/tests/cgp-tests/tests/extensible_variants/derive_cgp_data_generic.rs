//! `#[derive(CgpData)]` on a *generic* enum: the derive lifts the enum's type
//! parameters onto every generated impl and onto the `__Partial*` extractor
//! enums, so a variant's payload type is the corresponding type parameter rather
//! than a concrete type. Structural casts still line variants up by name, so a
//! two-variant instantiation upcasts into a three-variant one and downcasts back.
//!
//! This concept owns the variant expansion of `#[derive(CgpData)]`; this file is
//! the generic-enum snapshot.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md.

use core::marker::PhantomData;

use cgp::core::field::impls::{CanDowncast, CanUpcast};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_derive_cgp_data;

// Shows: the last four impls forward the wiring to `__PartialFooBarBazGeneric` and
//   `__PartialRefFooBarBazGeneric`, each with `Foo, Bar, Baz` before its markers:
//   `type Delegate = FooBarBazGeneric<Foo, Bar, Baz>`, and an `IsProviderFor` impl required of
//   `FooBarBazGeneric<Foo, Bar, Baz>`.
snapshot_derive_cgp_data! {
    #[derive(CgpData)]
    #[derive(Debug, Eq, PartialEq)]
    pub enum FooBarBazGeneric<Foo, Bar, Baz> {
        Foo(Foo),
        Bar(Bar),
        Baz(Baz),
    }

    expand_foo_bar_baz_generic(output) {
        insta::assert_snapshot!(output, @"
        impl<Foo, Bar, Baz> HasFields for FooBarBazGeneric<Foo, Bar, Baz> {
            type Fields = Either<
                Field<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>, Foo>,
                Either<
                    Field<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>, Bar>,
                    Either<Field<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>, Baz>, Void>,
                >,
            >;
        }
        impl<Foo, Bar, Baz> HasFieldsRef for FooBarBazGeneric<Foo, Bar, Baz> {
            type FieldsRef<'__a> = Either<
                Field<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>, &'__a Foo>,
                Either<
                    Field<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>, &'__a Bar>,
                    Either<
                        Field<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>, &'__a Baz>,
                        Void,
                    >,
                >,
            >
            where
                Self: '__a;
        }
        impl<Foo, Bar, Baz> FromFields for FooBarBazGeneric<Foo, Bar, Baz> {
            fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Foo(__field_0__)
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let __field_0__ = __field__.value;
                                Self::Bar(__field_0__)
                            }
                            Either::Right(__rest__) => {
                                match __rest__ {
                                    Either::Left(__field__) => {
                                        let __field_0__ = __field__.value;
                                        Self::Baz(__field_0__)
                                    }
                                    Either::Right(__rest__) => match __rest__ {}
                                }
                            }
                        }
                    }
                }
            }
        }
        impl<Foo, Bar, Baz> ToFields for FooBarBazGeneric<Foo, Bar, Baz> {
            fn to_fields(self) -> <Self as HasFields>::Fields {
                match self {
                    Self::Foo(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Bar(__field_0__) => {
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                    Self::Baz(__field_0__) => {
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: __field_0__,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        )
                    }
                }
            }
        }
        impl<Foo, Bar, Baz> ToFieldsRef for FooBarBazGeneric<Foo, Bar, Baz> {
            fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
            where
                Self: '__a,
            {
                match self {
                    Self::Foo(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Bar(__field_0__) => {
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                    Self::Baz(__field_0__) => {
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: __field_0__,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        )
                    }
                }
            }
        }
        impl<Foo, Bar, Baz> FromVariant<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>>
        for FooBarBazGeneric<Foo, Bar, Baz> {
            type Value = Foo;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >,
                __value__: <Self as FromVariant<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >>::Value,
            ) -> Self {
                Self::Foo(__value__)
            }
        }
        impl<Foo, Bar, Baz> FromVariant<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>>
        for FooBarBazGeneric<Foo, Bar, Baz> {
            type Value = Bar;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >,
                __value__: <Self as FromVariant<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >>::Value,
            ) -> Self {
                Self::Bar(__value__)
            }
        }
        impl<Foo, Bar, Baz> FromVariant<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>>
        for FooBarBazGeneric<Foo, Bar, Baz> {
            type Value = Baz;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >,
                __value__: <Self as FromVariant<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >>::Value,
            ) -> Self {
                Self::Baz(__value__)
            }
        }
        ///The partial extractor for [`FooBarBazGeneric`].
        pub enum __PartialFooBarBazGeneric<
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > {
            Foo(<__F0__ as MapType>::Map<Foo>),
            Bar(<__F1__ as MapType>::Map<Bar>),
            Baz(<__F2__ as MapType>::Map<Baz>),
        }
        ///The borrowed partial extractor for [`FooBarBazGeneric`].
        pub enum __PartialRefFooBarBazGeneric<
            '__a__,
            __R__: MapTypeRef,
            Foo: '__a__,
            Bar: '__a__,
            Baz: '__a__,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > {
            Foo(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Foo>>),
            Bar(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Bar>>),
            Baz(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Baz>>),
        }
        impl<Foo, Bar, Baz, __F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, __F1__, __F2__> {
            type Target = FooBarBazGeneric<Foo, Bar, Baz>;
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > PartialData
        for __PartialRefFooBarBazGeneric<'__a__, __R__, Foo, Bar, Baz, __F0__, __F1__, __F2__> {
            type Target = FooBarBazGeneric<Foo, Bar, Baz>;
        }
        impl<Foo, Bar, Baz> HasExtractor for FooBarBazGeneric<Foo, Bar, Baz> {
            type Extractor = __PartialFooBarBazGeneric<
                Foo,
                Bar,
                Baz,
                IsPresent,
                IsPresent,
                IsPresent,
            >;
            fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
                match self {
                    Self::Foo(__value__) => __PartialFooBarBazGeneric::Foo(__value__),
                    Self::Bar(__value__) => __PartialFooBarBazGeneric::Bar(__value__),
                    Self::Baz(__value__) => __PartialFooBarBazGeneric::Baz(__value__),
                }
            }
            fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
                match __extractor__ {
                    __PartialFooBarBazGeneric::Foo(__value__) => Self::Foo(__value__),
                    __PartialFooBarBazGeneric::Bar(__value__) => Self::Bar(__value__),
                    __PartialFooBarBazGeneric::Baz(__value__) => Self::Baz(__value__),
                }
            }
        }
        impl<Foo, Bar, Baz> HasExtractorRef for FooBarBazGeneric<Foo, Bar, Baz> {
            type ExtractorRef<'__a__> = __PartialRefFooBarBazGeneric<
                '__a__,
                IsRef,
                Foo,
                Bar,
                Baz,
                IsPresent,
                IsPresent,
                IsPresent,
            >
            where
                Self: '__a__;
            fn extractor_ref<'__a__>(
                &'__a__ self,
            ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
                match self {
                    Self::Foo(__value__) => __PartialRefFooBarBazGeneric::Foo(__value__),
                    Self::Bar(__value__) => __PartialRefFooBarBazGeneric::Bar(__value__),
                    Self::Baz(__value__) => __PartialRefFooBarBazGeneric::Baz(__value__),
                }
            }
        }
        impl<Foo, Bar, Baz> HasExtractorMut for FooBarBazGeneric<Foo, Bar, Baz> {
            type ExtractorMut<'__a__> = __PartialRefFooBarBazGeneric<
                '__a__,
                IsMut,
                Foo,
                Bar,
                Baz,
                IsPresent,
                IsPresent,
                IsPresent,
            >
            where
                Self: '__a__;
            fn extractor_mut<'__a__>(
                &'__a__ mut self,
            ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
                match self {
                    Self::Foo(__value__) => __PartialRefFooBarBazGeneric::Foo(__value__),
                    Self::Bar(__value__) => __PartialRefFooBarBazGeneric::Bar(__value__),
                    Self::Baz(__value__) => __PartialRefFooBarBazGeneric::Baz(__value__),
                }
            }
        }
        impl<Foo, Bar, Baz> FinalizeExtract
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, IsVoid, IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<'__a__, __R__: MapTypeRef, Foo, Bar, Baz> FinalizeExtract
        for __PartialRefFooBarBazGeneric<'__a__, __R__, Foo, Bar, Baz, IsVoid, IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<
            Foo,
            Bar,
            Baz,
            __F1__: MapType,
            __F2__: MapType,
        > ExtractField<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>>
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, IsPresent, __F1__, __F2__> {
            type Value = Foo;
            type Remainder = __PartialFooBarBazGeneric<Foo, Bar, Baz, IsVoid, __F1__, __F2__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Bar(__value__))
                    }
                    __PartialFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Baz(__value__))
                    }
                }
            }
        }
        impl<
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F2__: MapType,
        > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>>
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, IsPresent, __F2__> {
            type Value = Bar;
            type Remainder = __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, IsVoid, __F2__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Foo(__value__))
                    }
                    __PartialFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Baz(__value__))
                    }
                }
            }
        }
        impl<
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
        > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>>
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, __F1__, IsPresent> {
            type Value = Baz;
            type Remainder = __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, __F1__, IsVoid>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Foo(__value__))
                    }
                    __PartialFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Err(__PartialFooBarBazGeneric::Bar(__value__))
                    }
                    __PartialFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo,
            Bar,
            Baz,
            __F1__: MapType,
            __F2__: MapType,
        > ExtractField<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>>
        for __PartialRefFooBarBazGeneric<
            '__a__,
            __R__,
            Foo,
            Bar,
            Baz,
            IsPresent,
            __F1__,
            __F2__,
        > {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Foo>;
            type Remainder = __PartialRefFooBarBazGeneric<
                '__a__,
                __R__,
                Foo,
                Bar,
                Baz,
                IsVoid,
                __F1__,
                __F2__,
            >;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialRefFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialRefFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Bar(__value__))
                    }
                    __PartialRefFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Baz(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F2__: MapType,
        > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>>
        for __PartialRefFooBarBazGeneric<
            '__a__,
            __R__,
            Foo,
            Bar,
            Baz,
            __F0__,
            IsPresent,
            __F2__,
        > {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Bar>;
            type Remainder = __PartialRefFooBarBazGeneric<
                '__a__,
                __R__,
                Foo,
                Bar,
                Baz,
                __F0__,
                IsVoid,
                __F2__,
            >;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialRefFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Foo(__value__))
                    }
                    __PartialRefFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialRefFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Baz(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
        > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>>
        for __PartialRefFooBarBazGeneric<
            '__a__,
            __R__,
            Foo,
            Bar,
            Baz,
            __F0__,
            __F1__,
            IsPresent,
        > {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Baz>;
            type Remainder = __PartialRefFooBarBazGeneric<
                '__a__,
                __R__,
                Foo,
                Bar,
                Baz,
                __F0__,
                __F1__,
                IsVoid,
            >;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >>::Value,
                <Self as ExtractField<
                    Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>,
                >>::Remainder,
            > {
                match self {
                    __PartialRefFooBarBazGeneric::Foo(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Foo(__value__))
                    }
                    __PartialRefFooBarBazGeneric::Bar(__value__) => {
                        ::core::result::Result::Err(__PartialRefFooBarBazGeneric::Bar(__value__))
                    }
                    __PartialRefFooBarBazGeneric::Baz(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                }
            }
        }
        impl<
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
        > DelegateComponent<__Component__>
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, __F1__, __F2__> {
            type Delegate = FooBarBazGeneric<Foo, Bar, Baz>;
        }
        impl<
            Foo,
            Bar,
            Baz,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialFooBarBazGeneric<Foo, Bar, Baz, __F0__, __F1__, __F2__>
        where
            FooBarBazGeneric<
                Foo,
                Bar,
                Baz,
            >: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo: '__a__,
            Bar: '__a__,
            Baz: '__a__,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
        > DelegateComponent<__Component__>
        for __PartialRefFooBarBazGeneric<'__a__, __R__, Foo, Bar, Baz, __F0__, __F1__, __F2__> {
            type Delegate = FooBarBazGeneric<Foo, Bar, Baz>;
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            Foo: '__a__,
            Bar: '__a__,
            Baz: '__a__,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialRefFooBarBazGeneric<'__a__, __R__, Foo, Bar, Baz, __F0__, __F1__, __F2__>
        where
            FooBarBazGeneric<
                Foo,
                Bar,
                Baz,
            >: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        ")
    }
}

// A two-variant instantiation, used as the cast counterpart. Plain derive.
#[derive(Debug, Eq, PartialEq, CgpData)]
pub enum FooBarGeneric<Foo, Bar> {
    Foo(Foo),
    Bar(Bar),
}

pub type FooBarBaz = FooBarBazGeneric<u64, String, bool>;
pub type FooBar = FooBarGeneric<u64, String>;

#[test]
fn test_upcast() {
    assert_eq!(
        FooBar::Foo(1).upcast(PhantomData::<FooBarBaz>),
        FooBarBaz::Foo(1)
    );

    assert_eq!(
        FooBar::Bar("hello".to_owned()).upcast(PhantomData::<FooBarBaz>),
        FooBarBaz::Bar("hello".to_owned())
    );
}

#[test]
fn test_downcast() {
    assert_eq!(
        FooBarBaz::Foo(1).downcast(PhantomData::<FooBar>).ok(),
        Some(FooBar::Foo(1))
    );

    assert_eq!(
        FooBarBaz::Bar("hello".to_owned())
            .downcast(PhantomData::<FooBar>)
            .ok(),
        Some(FooBar::Bar("hello".to_owned()))
    );

    assert_eq!(
        FooBarBaz::Baz(true).downcast(PhantomData::<FooBar>).ok(),
        None
    );
}
