//! `#[derive(CgpData)]` on a concrete enum: the full variant machinery. Beyond
//! the `HasFields` field list, the derive emits the `FromVariant` constructors,
//! the `__Partial*` extractor enums, and the `HasExtractor`/`ExtractField`/
//! `FinalizeExtract` impls that deconstruct a value one variant at a time,
//! narrowing the remainder's type as each present variant is removed, and the
//! `DelegateComponent` and `IsProviderFor` impls that forward the enum's wiring
//! to both extractors.
//!
//! This concept owns the variant expansion of `#[derive(CgpData)]`; this file
//! is the canonical snapshot for a concrete (non-generic) enum. It also
//! exercises the extractor at runtime and the structural casts
//! (`CanUpcast`/`CanDowncast`) between enum shapes; the auxiliary enums are
//! plain derives, since the primary snapshot already pins the expansion.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md,
//! cgp-knowledge-base/cgp/reference/derives/derive_from_variant.md, and
//! cgp-knowledge-base/cgp/reference/derives/derive_extract_field.md.

use core::marker::PhantomData;

use cgp::core::field::impls::{CanDowncast, CanDowncastFields, CanUpcast};
use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractorRef};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_derive_cgp_data;

// Shows: the last four impls forward the wiring to both extractors:
//   `DelegateComponent<__Component__>` with `type Delegate = FooBarBaz`, and
//   `IsProviderFor<__Component__, __Context__, __Params__>` required of `FooBarBaz`, for
//   `__PartialFooBarBaz<__F0__, __F1__, __F2__>` and for
//   `__PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__>`.
snapshot_derive_cgp_data! {
    #[derive(CgpData)]
    #[derive(Debug, Eq, PartialEq)]
    pub enum FooBarBaz {
        Foo(u64),
        Bar(String),
        Baz(bool),
    }

    expand_foo_bar_baz(output) {
            insta::assert_snapshot!(output, @"
            impl HasFields for FooBarBaz {
                type Fields = Either<
                    Field<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>, u64>,
                    Either<
                        Field<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>, String>,
                        Either<Field<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>, bool>, Void>,
                    >,
                >;
            }
            impl HasFieldsRef for FooBarBaz {
                type FieldsRef<'__a> = Either<
                    Field<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>, &'__a u64>,
                    Either<
                        Field<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>, &'__a String>,
                        Either<
                            Field<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>, &'__a bool>,
                            Void,
                        >,
                    >,
                >
                where
                    Self: '__a;
            }
            impl FromFields for FooBarBaz {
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
            impl ToFields for FooBarBaz {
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
            impl ToFieldsRef for FooBarBaz {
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
            impl FromVariant<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>> for FooBarBaz {
                type Value = u64;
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
            impl FromVariant<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>> for FooBarBaz {
                type Value = String;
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
            impl FromVariant<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>> for FooBarBaz {
                type Value = bool;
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
            ///The partial extractor for [`FooBarBaz`].
            pub enum __PartialFooBarBaz<__F0__: MapType, __F1__: MapType, __F2__: MapType> {
                Foo(<__F0__ as MapType>::Map<u64>),
                Bar(<__F1__ as MapType>::Map<String>),
                Baz(<__F2__ as MapType>::Map<bool>),
            }
            ///The borrowed partial extractor for [`FooBarBaz`].
            pub enum __PartialRefFooBarBaz<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
            > {
                Foo(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
                Bar(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, String>>),
                Baz(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, bool>>),
            }
            impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
            for __PartialFooBarBaz<__F0__, __F1__, __F2__> {
                type Target = FooBarBaz;
            }
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
            > PartialData for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__> {
                type Target = FooBarBaz;
            }
            impl HasExtractor for FooBarBaz {
                type Extractor = __PartialFooBarBaz<IsPresent, IsPresent, IsPresent>;
                fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
                    match self {
                        Self::Foo(__value__) => __PartialFooBarBaz::Foo(__value__),
                        Self::Bar(__value__) => __PartialFooBarBaz::Bar(__value__),
                        Self::Baz(__value__) => __PartialFooBarBaz::Baz(__value__),
                    }
                }
                fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
                    match __extractor__ {
                        __PartialFooBarBaz::Foo(__value__) => Self::Foo(__value__),
                        __PartialFooBarBaz::Bar(__value__) => Self::Bar(__value__),
                        __PartialFooBarBaz::Baz(__value__) => Self::Baz(__value__),
                    }
                }
            }
            impl HasExtractorRef for FooBarBaz {
                type ExtractorRef<'__a__> = __PartialRefFooBarBaz<
                    '__a__,
                    IsRef,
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
                        Self::Foo(__value__) => __PartialRefFooBarBaz::Foo(__value__),
                        Self::Bar(__value__) => __PartialRefFooBarBaz::Bar(__value__),
                        Self::Baz(__value__) => __PartialRefFooBarBaz::Baz(__value__),
                    }
                }
            }
            impl HasExtractorMut for FooBarBaz {
                type ExtractorMut<'__a__> = __PartialRefFooBarBaz<
                    '__a__,
                    IsMut,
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
                        Self::Foo(__value__) => __PartialRefFooBarBaz::Foo(__value__),
                        Self::Bar(__value__) => __PartialRefFooBarBaz::Bar(__value__),
                        Self::Baz(__value__) => __PartialRefFooBarBaz::Baz(__value__),
                    }
                }
            }
            impl FinalizeExtract for __PartialFooBarBaz<IsVoid, IsVoid, IsVoid> {
                fn finalize_extract<__T__>(self) -> __T__ {
                    match self {}
                }
            }
            impl<'__a__, __R__: MapTypeRef> FinalizeExtract
            for __PartialRefFooBarBaz<'__a__, __R__, IsVoid, IsVoid, IsVoid> {
                fn finalize_extract<__T__>(self) -> __T__ {
                    match self {}
                }
            }
            impl<
                __F1__: MapType,
                __F2__: MapType,
            > ExtractField<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>>
            for __PartialFooBarBaz<IsPresent, __F1__, __F2__> {
                type Value = u64;
                type Remainder = __PartialFooBarBaz<IsVoid, __F1__, __F2__>;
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
                        __PartialFooBarBaz::Foo(__value__) => ::core::result::Result::Ok(__value__),
                        __PartialFooBarBaz::Bar(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Bar(__value__))
                        }
                        __PartialFooBarBaz::Baz(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Baz(__value__))
                        }
                    }
                }
            }
            impl<
                __F0__: MapType,
                __F2__: MapType,
            > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>>
            for __PartialFooBarBaz<__F0__, IsPresent, __F2__> {
                type Value = String;
                type Remainder = __PartialFooBarBaz<__F0__, IsVoid, __F2__>;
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
                        __PartialFooBarBaz::Foo(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Foo(__value__))
                        }
                        __PartialFooBarBaz::Bar(__value__) => ::core::result::Result::Ok(__value__),
                        __PartialFooBarBaz::Baz(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Baz(__value__))
                        }
                    }
                }
            }
            impl<
                __F0__: MapType,
                __F1__: MapType,
            > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>>
            for __PartialFooBarBaz<__F0__, __F1__, IsPresent> {
                type Value = bool;
                type Remainder = __PartialFooBarBaz<__F0__, __F1__, IsVoid>;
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
                        __PartialFooBarBaz::Foo(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Foo(__value__))
                        }
                        __PartialFooBarBaz::Bar(__value__) => {
                            ::core::result::Result::Err(__PartialFooBarBaz::Bar(__value__))
                        }
                        __PartialFooBarBaz::Baz(__value__) => ::core::result::Result::Ok(__value__),
                    }
                }
            }
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F1__: MapType,
                __F2__: MapType,
            > ExtractField<Symbol<3, Chars<'F', Chars<'o', Chars<'o', Nil>>>>>
            for __PartialRefFooBarBaz<'__a__, __R__, IsPresent, __F1__, __F2__> {
                type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
                type Remainder = __PartialRefFooBarBaz<'__a__, __R__, IsVoid, __F1__, __F2__>;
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
                        __PartialRefFooBarBaz::Foo(__value__) => {
                            ::core::result::Result::Ok(__value__)
                        }
                        __PartialRefFooBarBaz::Bar(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Bar(__value__))
                        }
                        __PartialRefFooBarBaz::Baz(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Baz(__value__))
                        }
                    }
                }
            }
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F2__: MapType,
            > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'r', Nil>>>>>
            for __PartialRefFooBarBaz<'__a__, __R__, __F0__, IsPresent, __F2__> {
                type Value = <__R__ as MapTypeRef>::Map<'__a__, String>;
                type Remainder = __PartialRefFooBarBaz<'__a__, __R__, __F0__, IsVoid, __F2__>;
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
                        __PartialRefFooBarBaz::Foo(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Foo(__value__))
                        }
                        __PartialRefFooBarBaz::Bar(__value__) => {
                            ::core::result::Result::Ok(__value__)
                        }
                        __PartialRefFooBarBaz::Baz(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Baz(__value__))
                        }
                    }
                }
            }
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F1__: MapType,
            > ExtractField<Symbol<3, Chars<'B', Chars<'a', Chars<'z', Nil>>>>>
            for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, IsPresent> {
                type Value = <__R__ as MapTypeRef>::Map<'__a__, bool>;
                type Remainder = __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, IsVoid>;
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
                        __PartialRefFooBarBaz::Foo(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Foo(__value__))
                        }
                        __PartialRefFooBarBaz::Bar(__value__) => {
                            ::core::result::Result::Err(__PartialRefFooBarBaz::Bar(__value__))
                        }
                        __PartialRefFooBarBaz::Baz(__value__) => {
                            ::core::result::Result::Ok(__value__)
                        }
                    }
                }
            }
            impl<
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
                __Component__,
            > DelegateComponent<__Component__> for __PartialFooBarBaz<__F0__, __F1__, __F2__> {
                type Delegate = FooBarBaz;
            }
            impl<
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
                __Component__,
                __Context__,
                __Params__: ?Sized,
            > IsProviderFor<__Component__, __Context__, __Params__>
            for __PartialFooBarBaz<__F0__, __F1__, __F2__>
            where
                FooBarBaz: IsProviderFor<__Component__, __Context__, __Params__>,
            {}
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
                __Component__,
            > DelegateComponent<__Component__>
            for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__> {
                type Delegate = FooBarBaz;
            }
            impl<
                '__a__,
                __R__: MapTypeRef,
                __F0__: MapType,
                __F1__: MapType,
                __F2__: MapType,
                __Component__,
                __Context__,
                __Params__: ?Sized,
            > IsProviderFor<__Component__, __Context__, __Params__>
            for __PartialRefFooBarBaz<'__a__, __R__, __F0__, __F1__, __F2__>
            where
                FooBarBaz: IsProviderFor<__Component__, __Context__, __Params__>,
            {}
            ")
    }
}

// Auxiliary enums, used as cast targets. These are plain derives: the primary
// snapshot above already pins the `#[derive(CgpData)]` expansion.
#[derive(Debug, Eq, PartialEq, CgpData)]
pub enum FooBar {
    Foo(u64),
    Bar(String),
}

#[derive(Debug, Eq, PartialEq, CgpData)]
pub enum Baz {
    Baz(bool),
}

#[derive(Debug, Eq, PartialEq, CgpData)]
pub enum BazBarFoo {
    Baz(bool),
    Bar(String),
    Foo(u64),
}

// Walk the extractor by hand: each `extract_field` pulls out one variant or
// hands back a remainder whose type no longer contains it, until the exhausted
// remainder is closed off with `finalize_extract`.
fn context_to_string(context: FooBarBaz) -> String {
    match context
        .extractor_ref()
        .extract_field(PhantomData::<Symbol!("Foo")>)
    {
        Ok(value) => value.to_string(),
        Err(remainder) => match remainder.extract_field(PhantomData::<Symbol!("Bar")>) {
            Ok(value) => value.to_string(),
            Err(remainder) => match remainder.extract_field(PhantomData::<Symbol!("Baz")>) {
                Ok(value) => value.to_string(),
                Err(remainder) => remainder.finalize_extract(),
            },
        },
    }
}

#[test]
fn test_basic_extractor() {
    assert_eq!(context_to_string(FooBarBaz::Foo(1)), "1");
    assert_eq!(
        context_to_string(FooBarBaz::Bar("hello".to_owned())),
        "hello"
    );
    assert_eq!(context_to_string(FooBarBaz::Baz(true)), "true");
}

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

    {
        let remainder = FooBarBaz::Baz(true)
            .downcast(PhantomData::<FooBar>)
            .unwrap_err();
        assert_eq!(
            remainder.downcast_fields(PhantomData::<Baz>).ok(),
            Some(Baz::Baz(true))
        );
    }

    assert_eq!(
        FooBarBaz::Foo(1).downcast(PhantomData::<BazBarFoo>).ok(),
        Some(BazBarFoo::Foo(1))
    );

    assert_eq!(
        FooBarBaz::Bar("hello".to_owned())
            .downcast(PhantomData::<BazBarFoo>)
            .ok(),
        Some(BazBarFoo::Bar("hello".to_owned()))
    );

    assert_eq!(
        FooBarBaz::Baz(true).downcast(PhantomData::<BazBarFoo>).ok(),
        Some(BazBarFoo::Baz(true))
    );
}
