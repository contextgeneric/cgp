//! `#[derive(CgpData)]` on an enum mixing a newtype variant with the three forms
//! of a variant with no fields: `Closed`, `Paused()`, and `Archived {}`. Each
//! empty variant carries the payload `Nil` throughout: `HasFields` lists it as
//! `Field<Tag, Nil>`, `FromVariant` takes a `Nil` and builds the variant with
//! `{}`, and the extractors match it with `{ .. }`, both braced forms working for
//! all three. The owned extractor holds `Nil`, the shared one a promoted `&Nil`,
//! and the mutable one a leaked `Box<Nil>`, since Rust does not promote
//! `&mut Nil`. That `Box` is written bare and resolved where the derive is used.
//!
//! This concept owns the variant expansion of `#[derive(CgpData)]`; this file is
//! the empty-variant snapshot, and `empty_variants.rs` exercises its behavior.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_variant.md and
//! cgp-knowledge-base/cgp/implementation/entrypoints/derive_cgp_data.md.

use cgp_macro_test_util::snapshot_derive_cgp_data;

// Shows: the last four impls forward the wiring to `__PartialStatus` and `__PartialRefStatus`, the
//   borrowed one after `'__a__` and `__R__`: `type Delegate = Status`, and an `IsProviderFor` impl
//   required of `Status`.
snapshot_derive_cgp_data! {
    #[derive(CgpData)]
    pub enum Status {
        Active(u64),
        Closed,
        Paused(),
        Archived {},
    }

    expand_status(output) {
        insta::assert_snapshot!(output, @"
        impl HasFields for Status {
            type Fields = Either<
                Field<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                    u64,
                >,
                Either<
                    Field<
                        Symbol<
                            6,
                            Chars<
                                'C',
                                Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                            >,
                        >,
                        Nil,
                    >,
                    Either<
                        Field<
                            Symbol<
                                6,
                                Chars<
                                    'P',
                                    Chars<
                                        'a',
                                        Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                            Nil,
                        >,
                        Either<
                            Field<
                                Symbol<
                                    8,
                                    Chars<
                                        'A',
                                        Chars<
                                            'r',
                                            Chars<
                                                'c',
                                                Chars<
                                                    'h',
                                                    Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                                >,
                                            >,
                                        >,
                                    >,
                                >,
                                Nil,
                            >,
                            Void,
                        >,
                    >,
                >,
            >;
        }
        impl HasFieldsRef for Status {
            type FieldsRef<'__a> = Either<
                Field<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                    &'__a u64,
                >,
                Either<
                    Field<
                        Symbol<
                            6,
                            Chars<
                                'C',
                                Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                            >,
                        >,
                        Nil,
                    >,
                    Either<
                        Field<
                            Symbol<
                                6,
                                Chars<
                                    'P',
                                    Chars<
                                        'a',
                                        Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                            Nil,
                        >,
                        Either<
                            Field<
                                Symbol<
                                    8,
                                    Chars<
                                        'A',
                                        Chars<
                                            'r',
                                            Chars<
                                                'c',
                                                Chars<
                                                    'h',
                                                    Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                                >,
                                            >,
                                        >,
                                    >,
                                >,
                                Nil,
                            >,
                            Void,
                        >,
                    >,
                >,
            >
            where
                Self: '__a;
        }
        impl FromFields for Status {
            fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Active(__field_0__)
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let Nil = __field__.value;
                                Self::Closed
                            }
                            Either::Right(__rest__) => {
                                match __rest__ {
                                    Either::Left(__field__) => {
                                        let Nil = __field__.value;
                                        Self::Paused()
                                    }
                                    Either::Right(__rest__) => {
                                        match __rest__ {
                                            Either::Left(__field__) => {
                                                let Nil = __field__.value;
                                                Self::Archived {}
                                            }
                                            Either::Right(__rest__) => match __rest__ {}
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        impl ToFields for Status {
            fn to_fields(self) -> <Self as HasFields>::Fields {
                match self {
                    Self::Active(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Closed => {
                        Either::Right(
                            Either::Left(Field {
                                value: Nil,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                    Self::Paused() => {
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: Nil,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        )
                    }
                    Self::Archived {} => {
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Left(Field {
                                        value: Nil,
                                        phantom: ::core::marker::PhantomData,
                                    }),
                                ),
                            ),
                        )
                    }
                }
            }
        }
        impl ToFieldsRef for Status {
            fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
            where
                Self: '__a,
            {
                match self {
                    Self::Active(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Closed => {
                        Either::Right(
                            Either::Left(Field {
                                value: Nil,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                    Self::Paused() => {
                        Either::Right(
                            Either::Right(
                                Either::Left(Field {
                                    value: Nil,
                                    phantom: ::core::marker::PhantomData,
                                }),
                            ),
                        )
                    }
                    Self::Archived {} => {
                        Either::Right(
                            Either::Right(
                                Either::Right(
                                    Either::Left(Field {
                                        value: Nil,
                                        phantom: ::core::marker::PhantomData,
                                    }),
                                ),
                            ),
                        )
                    }
                }
            }
        }
        impl FromVariant<
            Symbol<
                6,
                Chars<'A', Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>>,
            >,
        > for Status {
            type Value = u64;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
                __value__: <Self as FromVariant<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Active(__value__)
            }
        }
        impl FromVariant<
            Symbol<
                6,
                Chars<'C', Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for Status {
            type Value = Nil;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
                _: <Self as FromVariant<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Closed {}
            }
        }
        impl FromVariant<
            Symbol<
                6,
                Chars<'P', Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for Status {
            type Value = Nil;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
                _: <Self as FromVariant<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Paused {}
            }
        }
        impl FromVariant<
            Symbol<
                8,
                Chars<
                    'A',
                    Chars<
                        'r',
                        Chars<
                            'c',
                            Chars<'h', Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            >,
        > for Status {
            type Value = Nil;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
                _: <Self as FromVariant<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Archived {}
            }
        }
        ///The partial extractor for [`Status`].
        pub enum __PartialStatus<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > {
            Active(<__F0__ as MapType>::Map<u64>),
            Closed(<__F1__ as MapType>::Map<Nil>),
            Paused(<__F2__ as MapType>::Map<Nil>),
            Archived(<__F3__ as MapType>::Map<Nil>),
        }
        ///The borrowed partial extractor for [`Status`].
        pub enum __PartialRefStatus<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > {
            Active(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, u64>>),
            Closed(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
            Paused(<__F2__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
            Archived(<__F3__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Nil>>),
        }
        impl<__F0__: MapType, __F1__: MapType, __F2__: MapType, __F3__: MapType> PartialData
        for __PartialStatus<__F0__, __F1__, __F2__, __F3__> {
            type Target = Status;
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > PartialData for __PartialRefStatus<'__a__, __R__, __F0__, __F1__, __F2__, __F3__> {
            type Target = Status;
        }
        impl HasExtractor for Status {
            type Extractor = __PartialStatus<IsPresent, IsPresent, IsPresent, IsPresent>;
            fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
                match self {
                    Self::Active(__value__) => __PartialStatus::Active(__value__),
                    Self::Closed { .. } => __PartialStatus::Closed(Nil),
                    Self::Paused { .. } => __PartialStatus::Paused(Nil),
                    Self::Archived { .. } => __PartialStatus::Archived(Nil),
                }
            }
            fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
                match __extractor__ {
                    __PartialStatus::Active(__value__) => Self::Active(__value__),
                    __PartialStatus::Closed(_) => Self::Closed {},
                    __PartialStatus::Paused(_) => Self::Paused {},
                    __PartialStatus::Archived(_) => Self::Archived {},
                }
            }
        }
        impl HasExtractorRef for Status {
            type ExtractorRef<'__a__> = __PartialRefStatus<
                '__a__,
                IsRef,
                IsPresent,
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
                    Self::Active(__value__) => __PartialRefStatus::Active(__value__),
                    Self::Closed { .. } => __PartialRefStatus::Closed(&Nil),
                    Self::Paused { .. } => __PartialRefStatus::Paused(&Nil),
                    Self::Archived { .. } => __PartialRefStatus::Archived(&Nil),
                }
            }
        }
        impl HasExtractorMut for Status {
            type ExtractorMut<'__a__> = __PartialRefStatus<
                '__a__,
                IsMut,
                IsPresent,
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
                    Self::Active(__value__) => __PartialRefStatus::Active(__value__),
                    Self::Closed { .. } => __PartialRefStatus::Closed(Box::leak(Box::new(Nil))),
                    Self::Paused { .. } => __PartialRefStatus::Paused(Box::leak(Box::new(Nil))),
                    Self::Archived { .. } => {
                        __PartialRefStatus::Archived(Box::leak(Box::new(Nil)))
                    }
                }
            }
        }
        impl FinalizeExtract for __PartialStatus<IsVoid, IsVoid, IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<'__a__, __R__: MapTypeRef> FinalizeExtract
        for __PartialRefStatus<'__a__, __R__, IsVoid, IsVoid, IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'A', Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>>,
            >,
        > for __PartialStatus<IsPresent, __F1__, __F2__, __F3__> {
            type Value = u64;
            type Remainder = __PartialStatus<IsVoid, __F1__, __F2__, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialStatus::Active(__value__) => ::core::result::Result::Ok(__value__),
                    __PartialStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Closed(__value__))
                    }
                    __PartialStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Paused(__value__))
                    }
                    __PartialStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            __F0__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'C', Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for __PartialStatus<__F0__, IsPresent, __F2__, __F3__> {
            type Value = Nil;
            type Remainder = __PartialStatus<__F0__, IsVoid, __F2__, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Active(__value__))
                    }
                    __PartialStatus::Closed(__value__) => ::core::result::Result::Ok(__value__),
                    __PartialStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Paused(__value__))
                    }
                    __PartialStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'P', Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for __PartialStatus<__F0__, __F1__, IsPresent, __F3__> {
            type Value = Nil;
            type Remainder = __PartialStatus<__F0__, __F1__, IsVoid, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Active(__value__))
                    }
                    __PartialStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Closed(__value__))
                    }
                    __PartialStatus::Paused(__value__) => ::core::result::Result::Ok(__value__),
                    __PartialStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > ExtractField<
            Symbol<
                8,
                Chars<
                    'A',
                    Chars<
                        'r',
                        Chars<
                            'c',
                            Chars<'h', Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            >,
        > for __PartialStatus<__F0__, __F1__, __F2__, IsPresent> {
            type Value = Nil;
            type Remainder = __PartialStatus<__F0__, __F1__, __F2__, IsVoid>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Active(__value__))
                    }
                    __PartialStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Closed(__value__))
                    }
                    __PartialStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialStatus::Paused(__value__))
                    }
                    __PartialStatus::Archived(__value__) => ::core::result::Result::Ok(__value__),
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'A', Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>>,
            >,
        > for __PartialRefStatus<'__a__, __R__, IsPresent, __F1__, __F2__, __F3__> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, u64>;
            type Remainder = __PartialRefStatus<'__a__, __R__, IsVoid, __F1__, __F2__, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'A',
                            Chars<'c', Chars<'t', Chars<'i', Chars<'v', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefStatus::Active(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialRefStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Closed(__value__))
                    }
                    __PartialRefStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Paused(__value__))
                    }
                    __PartialRefStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F2__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'C', Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for __PartialRefStatus<'__a__, __R__, __F0__, IsPresent, __F2__, __F3__> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
            type Remainder = __PartialRefStatus<'__a__, __R__, __F0__, IsVoid, __F2__, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'l', Chars<'o', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Active(__value__))
                    }
                    __PartialRefStatus::Closed(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialRefStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Paused(__value__))
                    }
                    __PartialRefStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F3__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'P', Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>>,
            >,
        > for __PartialRefStatus<'__a__, __R__, __F0__, __F1__, IsPresent, __F3__> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
            type Remainder = __PartialRefStatus<'__a__, __R__, __F0__, __F1__, IsVoid, __F3__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'P',
                            Chars<'a', Chars<'u', Chars<'s', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Active(__value__))
                    }
                    __PartialRefStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Closed(__value__))
                    }
                    __PartialRefStatus::Paused(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                    __PartialRefStatus::Archived(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Archived(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > ExtractField<
            Symbol<
                8,
                Chars<
                    'A',
                    Chars<
                        'r',
                        Chars<
                            'c',
                            Chars<'h', Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>>,
                        >,
                    >,
                >,
            >,
        > for __PartialRefStatus<'__a__, __R__, __F0__, __F1__, __F2__, IsPresent> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Nil>;
            type Remainder = __PartialRefStatus<'__a__, __R__, __F0__, __F1__, __F2__, IsVoid>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        8,
                        Chars<
                            'A',
                            Chars<
                                'r',
                                Chars<
                                    'c',
                                    Chars<
                                        'h',
                                        Chars<'i', Chars<'v', Chars<'e', Chars<'d', Nil>>>>,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefStatus::Active(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Active(__value__))
                    }
                    __PartialRefStatus::Closed(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Closed(__value__))
                    }
                    __PartialRefStatus::Paused(__value__) => {
                        ::core::result::Result::Err(__PartialRefStatus::Paused(__value__))
                    }
                    __PartialRefStatus::Archived(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                }
            }
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
            __Component__,
        > DelegateComponent<__Component__> for __PartialStatus<__F0__, __F1__, __F2__, __F3__> {
            type Delegate = Status;
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialStatus<__F0__, __F1__, __F2__, __F3__>
        where
            Status: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
            __Component__,
        > DelegateComponent<__Component__>
        for __PartialRefStatus<'__a__, __R__, __F0__, __F1__, __F2__, __F3__> {
            type Delegate = Status;
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __F3__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialRefStatus<'__a__, __R__, __F0__, __F1__, __F2__, __F3__>
        where
            Status: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        ")
    }
}
