//! `#[derive(CgpData)]` on a *tuple* (unnamed-field) struct.
//!
//! Positional fields are tagged with `Index<N>` instead of `Symbol!`, so the
//! whole record spine — field access, the `Cons` field list, the `__Partial…`
//! builder — is keyed by index. Otherwise the expansion mirrors the named-field
//! case pinned by `record_derive`.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md.

use cgp_macro_test_util::snapshot_derive_cgp_data;

// Shows: after the builder impls, the impls that forward the wiring: `DelegateComponent` for
//   `__PartialContext<__F0__, __F1__, __F2__>` with `type Delegate = Context`, and an
//   `IsProviderFor` impl required of `Context`.
snapshot_derive_cgp_data! {
    #[derive(CgpData)]
    pub struct Context(pub u64, pub String, pub bool);

    expand_context(output) {
        insta::assert_snapshot!(output, @"
        impl HasField<Index<0>> for Context {
            type Value = u64;
            fn get_field(&self, key: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
                &self.0
            }
        }
        impl HasFieldMut<Index<0>> for Context {
            fn get_field_mut(
                &mut self,
                key: ::core::marker::PhantomData<Index<0>>,
            ) -> &mut Self::Value {
                &mut self.0
            }
        }
        impl HasField<Index<1>> for Context {
            type Value = String;
            fn get_field(&self, key: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
                &self.1
            }
        }
        impl HasFieldMut<Index<1>> for Context {
            fn get_field_mut(
                &mut self,
                key: ::core::marker::PhantomData<Index<1>>,
            ) -> &mut Self::Value {
                &mut self.1
            }
        }
        impl HasField<Index<2>> for Context {
            type Value = bool;
            fn get_field(&self, key: ::core::marker::PhantomData<Index<2>>) -> &Self::Value {
                &self.2
            }
        }
        impl HasFieldMut<Index<2>> for Context {
            fn get_field_mut(
                &mut self,
                key: ::core::marker::PhantomData<Index<2>>,
            ) -> &mut Self::Value {
                &mut self.2
            }
        }
        impl HasFields for Context {
            type Fields = Cons<
                Field<Index<0>, u64>,
                Cons<Field<Index<1>, String>, Cons<Field<Index<2>, bool>, Nil>>,
            >;
        }
        impl HasFieldsRef for Context {
            type FieldsRef<'__a> = Cons<
                Field<Index<0>, &'__a u64>,
                Cons<Field<Index<1>, &'__a String>, Cons<Field<Index<2>, &'__a bool>, Nil>>,
            >
            where
                Self: '__a;
        }
        impl FromFields for Context {
            fn from_fields(
                Cons(__field_0__, Cons(__field_1__, Cons(__field_2__, Nil))): Self::Fields,
            ) -> Self {
                Self(__field_0__.value, __field_1__.value, __field_2__.value)
            }
        }
        impl ToFields for Context {
            fn to_fields(self) -> Self::Fields {
                Cons(
                    Field {
                        value: self.0,
                        phantom: ::core::marker::PhantomData,
                    },
                    Cons(
                        Field {
                            value: self.1,
                            phantom: ::core::marker::PhantomData,
                        },
                        Cons(
                            Field {
                                value: self.2,
                                phantom: ::core::marker::PhantomData,
                            },
                            Nil,
                        ),
                    ),
                )
            }
        }
        impl ToFieldsRef for Context {
            fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
            where
                Self: '__a,
            {
                Cons(
                    Field {
                        value: &self.0,
                        phantom: ::core::marker::PhantomData,
                    },
                    Cons(
                        Field {
                            value: &self.1,
                            phantom: ::core::marker::PhantomData,
                        },
                        Cons(
                            Field {
                                value: &self.2,
                                phantom: ::core::marker::PhantomData,
                            },
                            Nil,
                        ),
                    ),
                )
            }
        }
        ///The partial builder for [`Context`].
        pub struct __PartialContext<__F0__: MapType, __F1__: MapType, __F2__: MapType>(
            pub <__F0__ as MapType>::Map<u64>,
            pub <__F1__ as MapType>::Map<String>,
            pub <__F2__ as MapType>::Map<bool>,
        );
        impl HasBuilder for Context {
            type Builder = __PartialContext<IsNothing, IsNothing, IsNothing>;
            fn builder() -> Self::Builder {
                __PartialContext {
                    0: (),
                    1: (),
                    2: (),
                }
            }
        }
        impl IntoBuilder for Context {
            type Builder = __PartialContext<IsPresent, IsPresent, IsPresent>;
            fn into_builder(self) -> Self::Builder {
                __PartialContext {
                    0: self.0,
                    1: self.1,
                    2: self.2,
                }
            }
        }
        impl<__F0__: MapType, __F1__: MapType, __F2__: MapType> PartialData
        for __PartialContext<__F0__, __F1__, __F2__> {
            type Target = Context;
        }
        impl FinalizeBuild for __PartialContext<IsPresent, IsPresent, IsPresent> {
            fn finalize_build(self) -> Self::Target {
                Context {
                    0: self.0,
                    1: self.1,
                    2: self.2,
                }
            }
        }
        impl<
            __M1__: MapType,
            __M2__: MapType,
            __F1__: MapType,
            __F2__: MapType,
        > UpdateField<Index<0>, __M2__> for __PartialContext<__M1__, __F1__, __F2__> {
            type Value = u64;
            type Mapper = __M1__;
            type Output = __PartialContext<__M2__, __F1__, __F2__>;
            fn update_field(
                self,
                _tag: ::core::marker::PhantomData<Index<0>>,
                __value__: __M2__::Map<Self::Value>,
            ) -> (__M1__::Map<Self::Value>, Self::Output) {
                (
                    self.0,
                    __PartialContext {
                        0: __value__,
                        1: self.1,
                        2: self.2,
                    },
                )
            }
        }
        impl<
            __F0__: MapType,
            __M1__: MapType,
            __M2__: MapType,
            __F2__: MapType,
        > UpdateField<Index<1>, __M2__> for __PartialContext<__F0__, __M1__, __F2__> {
            type Value = String;
            type Mapper = __M1__;
            type Output = __PartialContext<__F0__, __M2__, __F2__>;
            fn update_field(
                self,
                _tag: ::core::marker::PhantomData<Index<1>>,
                __value__: __M2__::Map<Self::Value>,
            ) -> (__M1__::Map<Self::Value>, Self::Output) {
                (
                    self.1,
                    __PartialContext {
                        0: self.0,
                        1: __value__,
                        2: self.2,
                    },
                )
            }
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __M1__: MapType,
            __M2__: MapType,
        > UpdateField<Index<2>, __M2__> for __PartialContext<__F0__, __F1__, __M1__> {
            type Value = bool;
            type Mapper = __M1__;
            type Output = __PartialContext<__F0__, __F1__, __M2__>;
            fn update_field(
                self,
                _tag: ::core::marker::PhantomData<Index<2>>,
                __value__: __M2__::Map<Self::Value>,
            ) -> (__M1__::Map<Self::Value>, Self::Output) {
                (
                    self.2,
                    __PartialContext {
                        0: self.0,
                        1: self.1,
                        2: __value__,
                    },
                )
            }
        }
        impl<__F1__: MapType, __F2__: MapType> HasField<Index<0>>
        for __PartialContext<IsPresent, __F1__, __F2__> {
            type Value = u64;
            fn get_field(&self, tag: ::core::marker::PhantomData<Index<0>>) -> &Self::Value {
                &self.0
            }
        }
        impl<__F0__: MapType, __F2__: MapType> HasField<Index<1>>
        for __PartialContext<__F0__, IsPresent, __F2__> {
            type Value = String;
            fn get_field(&self, tag: ::core::marker::PhantomData<Index<1>>) -> &Self::Value {
                &self.1
            }
        }
        impl<__F0__: MapType, __F1__: MapType> HasField<Index<2>>
        for __PartialContext<__F0__, __F1__, IsPresent> {
            type Value = bool;
            fn get_field(&self, tag: ::core::marker::PhantomData<Index<2>>) -> &Self::Value {
                &self.2
            }
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
        > DelegateComponent<__Component__> for __PartialContext<__F0__, __F1__, __F2__> {
            type Delegate = Context;
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __F2__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialContext<__F0__, __F1__, __F2__>
        where
            Context: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        ")
    }
}
