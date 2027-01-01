//! `#[derive(CgpData)]` on an enum whose variants carry *struct* payloads
//! (`Shape::Circle(Circle)`, `Shape::Rectangle(Rectangle)`). The variant machinery
//! is identical to a scalar-payload enum — the payload type is simply the
//! variant's `Value` — and the multi-character variant names (`Circle`,
//! `Rectangle`) show the full `Symbol!` character chains in the expansion.
//!
//! This concept owns the variant expansion of `#[derive(CgpData)]`; this file is
//! the struct-payload snapshot. It also exercises the extractor at runtime plus
//! the widening/narrowing casts against enums of different arity
//! (`ShapePlus`/`TriangleOnly`), which are plain derives.
//!
//! See cgp-knowledge-base/cgp/reference/derives/derive_cgp_data.md and
//! cgp-knowledge-base/cgp/reference/derives/derive_extract_field.md.

use core::marker::PhantomData;
use std::f64::consts::PI;

use cgp::core::field::impls::{CanDowncast, CanDowncastFields, CanUpcast};
use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_derive_cgp_data;

// Shows: the last four impls forward the wiring to `__PartialShape` and `__PartialRefShape`, the
//   borrowed one after `'__a__` and `__R__`: `type Delegate = Shape`, and an `IsProviderFor` impl
//   required of `Shape`.
snapshot_derive_cgp_data! {
    #[derive(CgpData)]
    #[derive(Debug, PartialEq)]
    pub enum Shape {
        Circle(Circle),
        Rectangle(Rectangle),
    }

    expand_shape(output) {
        insta::assert_snapshot!(output, @"
        impl HasFields for Shape {
            type Fields = Either<
                Field<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                    Circle,
                >,
                Either<
                    Field<
                        Symbol<
                            9,
                            Chars<
                                'R',
                                Chars<
                                    'e',
                                    Chars<
                                        'c',
                                        Chars<
                                            't',
                                            Chars<
                                                'a',
                                                Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                            >,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                        Rectangle,
                    >,
                    Void,
                >,
            >;
        }
        impl HasFieldsRef for Shape {
            type FieldsRef<'__a> = Either<
                Field<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                    &'__a Circle,
                >,
                Either<
                    Field<
                        Symbol<
                            9,
                            Chars<
                                'R',
                                Chars<
                                    'e',
                                    Chars<
                                        'c',
                                        Chars<
                                            't',
                                            Chars<
                                                'a',
                                                Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                            >,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                        &'__a Rectangle,
                    >,
                    Void,
                >,
            >
            where
                Self: '__a;
        }
        impl FromFields for Shape {
            fn from_fields(__rest__: <Self as HasFields>::Fields) -> Self {
                match __rest__ {
                    Either::Left(__field__) => {
                        let __field_0__ = __field__.value;
                        Self::Circle(__field_0__)
                    }
                    Either::Right(__rest__) => {
                        match __rest__ {
                            Either::Left(__field__) => {
                                let __field_0__ = __field__.value;
                                Self::Rectangle(__field_0__)
                            }
                            Either::Right(__rest__) => match __rest__ {}
                        }
                    }
                }
            }
        }
        impl ToFields for Shape {
            fn to_fields(self) -> <Self as HasFields>::Fields {
                match self {
                    Self::Circle(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Rectangle(__field_0__) => {
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                }
            }
        }
        impl ToFieldsRef for Shape {
            fn to_fields_ref<'__a>(&'__a self) -> <Self as HasFieldsRef>::FieldsRef<'__a>
            where
                Self: '__a,
            {
                match self {
                    Self::Circle(__field_0__) => {
                        Either::Left(Field {
                            value: __field_0__,
                            phantom: ::core::marker::PhantomData,
                        })
                    }
                    Self::Rectangle(__field_0__) => {
                        Either::Right(
                            Either::Left(Field {
                                value: __field_0__,
                                phantom: ::core::marker::PhantomData,
                            }),
                        )
                    }
                }
            }
        }
        impl FromVariant<
            Symbol<
                6,
                Chars<'C', Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>>,
            >,
        > for Shape {
            type Value = Circle;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
                __value__: <Self as FromVariant<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Circle(__value__)
            }
        }
        impl FromVariant<
            Symbol<
                9,
                Chars<
                    'R',
                    Chars<
                        'e',
                        Chars<
                            'c',
                            Chars<
                                't',
                                Chars<'a', Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>>,
                            >,
                        >,
                    >,
                >,
            >,
        > for Shape {
            type Value = Rectangle;
            fn from_variant(
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
                __value__: <Self as FromVariant<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
            ) -> Self {
                Self::Rectangle(__value__)
            }
        }
        ///The partial extractor for [`Shape`].
        pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
            Circle(<__F0__ as MapType>::Map<Circle>),
            Rectangle(<__F1__ as MapType>::Map<Rectangle>),
        }
        ///The borrowed partial extractor for [`Shape`].
        pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
            Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
            Rectangle(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Rectangle>>),
        }
        impl<__F0__: MapType, __F1__: MapType> PartialData for __PartialShape<__F0__, __F1__> {
            type Target = Shape;
        }
        impl<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> PartialData
        for __PartialRefShape<'__a__, __R__, __F0__, __F1__> {
            type Target = Shape;
        }
        impl HasExtractor for Shape {
            type Extractor = __PartialShape<IsPresent, IsPresent>;
            fn to_extractor(self) -> <Self as HasExtractor>::Extractor {
                match self {
                    Self::Circle(__value__) => __PartialShape::Circle(__value__),
                    Self::Rectangle(__value__) => __PartialShape::Rectangle(__value__),
                }
            }
            fn from_extractor(__extractor__: <Self as HasExtractor>::Extractor) -> Self {
                match __extractor__ {
                    __PartialShape::Circle(__value__) => Self::Circle(__value__),
                    __PartialShape::Rectangle(__value__) => Self::Rectangle(__value__),
                }
            }
        }
        impl HasExtractorRef for Shape {
            type ExtractorRef<'__a__> = __PartialRefShape<'__a__, IsRef, IsPresent, IsPresent>
            where
                Self: '__a__;
            fn extractor_ref<'__a__>(
                &'__a__ self,
            ) -> <Self as HasExtractorRef>::ExtractorRef<'__a__> {
                match self {
                    Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
                    Self::Rectangle(__value__) => __PartialRefShape::Rectangle(__value__),
                }
            }
        }
        impl HasExtractorMut for Shape {
            type ExtractorMut<'__a__> = __PartialRefShape<'__a__, IsMut, IsPresent, IsPresent>
            where
                Self: '__a__;
            fn extractor_mut<'__a__>(
                &'__a__ mut self,
            ) -> <Self as HasExtractorMut>::ExtractorMut<'__a__> {
                match self {
                    Self::Circle(__value__) => __PartialRefShape::Circle(__value__),
                    Self::Rectangle(__value__) => __PartialRefShape::Rectangle(__value__),
                }
            }
        }
        impl FinalizeExtract for __PartialShape<IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<'__a__, __R__: MapTypeRef> FinalizeExtract
        for __PartialRefShape<'__a__, __R__, IsVoid, IsVoid> {
            fn finalize_extract<__T__>(self) -> __T__ {
                match self {}
            }
        }
        impl<
            __F1__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'C', Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>>,
            >,
        > for __PartialShape<IsPresent, __F1__> {
            type Value = Circle;
            type Remainder = __PartialShape<IsVoid, __F1__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
                    __PartialShape::Rectangle(__value__) => {
                        ::core::result::Result::Err(__PartialShape::Rectangle(__value__))
                    }
                }
            }
        }
        impl<
            __F0__: MapType,
        > ExtractField<
            Symbol<
                9,
                Chars<
                    'R',
                    Chars<
                        'e',
                        Chars<
                            'c',
                            Chars<
                                't',
                                Chars<'a', Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>>,
                            >,
                        >,
                    >,
                >,
            >,
        > for __PartialShape<__F0__, IsPresent> {
            type Value = Rectangle;
            type Remainder = __PartialShape<__F0__, IsVoid>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialShape::Circle(__value__) => {
                        ::core::result::Result::Err(__PartialShape::Circle(__value__))
                    }
                    __PartialShape::Rectangle(__value__) => ::core::result::Result::Ok(__value__),
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F1__: MapType,
        > ExtractField<
            Symbol<
                6,
                Chars<'C', Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>>,
            >,
        > for __PartialRefShape<'__a__, __R__, IsPresent, __F1__> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Circle>;
            type Remainder = __PartialRefShape<'__a__, __R__, IsVoid, __F1__>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        6,
                        Chars<
                            'C',
                            Chars<'i', Chars<'r', Chars<'c', Chars<'l', Chars<'e', Nil>>>>>,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
                    __PartialRefShape::Rectangle(__value__) => {
                        ::core::result::Result::Err(__PartialRefShape::Rectangle(__value__))
                    }
                }
            }
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
        > ExtractField<
            Symbol<
                9,
                Chars<
                    'R',
                    Chars<
                        'e',
                        Chars<
                            'c',
                            Chars<
                                't',
                                Chars<'a', Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>>,
                            >,
                        >,
                    >,
                >,
            >,
        > for __PartialRefShape<'__a__, __R__, __F0__, IsPresent> {
            type Value = <__R__ as MapTypeRef>::Map<'__a__, Rectangle>;
            type Remainder = __PartialRefShape<'__a__, __R__, __F0__, IsVoid>;
            fn extract_field(
                self,
                _tag: ::core::marker::PhantomData<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
            ) -> ::core::result::Result<
                <Self as ExtractField<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Value,
                <Self as ExtractField<
                    Symbol<
                        9,
                        Chars<
                            'R',
                            Chars<
                                'e',
                                Chars<
                                    'c',
                                    Chars<
                                        't',
                                        Chars<
                                            'a',
                                            Chars<'n', Chars<'g', Chars<'l', Chars<'e', Nil>>>>,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::Remainder,
            > {
                match self {
                    __PartialRefShape::Circle(__value__) => {
                        ::core::result::Result::Err(__PartialRefShape::Circle(__value__))
                    }
                    __PartialRefShape::Rectangle(__value__) => {
                        ::core::result::Result::Ok(__value__)
                    }
                }
            }
        }
        impl<__F0__: MapType, __F1__: MapType, __Component__> DelegateComponent<__Component__>
        for __PartialShape<__F0__, __F1__> {
            type Delegate = Shape;
        }
        impl<
            __F0__: MapType,
            __F1__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialShape<__F0__, __F1__>
        where
            Shape: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __Component__,
        > DelegateComponent<__Component__> for __PartialRefShape<'__a__, __R__, __F0__, __F1__> {
            type Delegate = Shape;
        }
        impl<
            '__a__,
            __R__: MapTypeRef,
            __F0__: MapType,
            __F1__: MapType,
            __Component__,
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<__Component__, __Context__, __Params__>
        for __PartialRefShape<'__a__, __R__, __F0__, __F1__>
        where
            Shape: IsProviderFor<__Component__, __Context__, __Params__>,
        {}
        ")
    }
}

// Cast targets of different arity. Plain derives: the snapshot above pins the
// `#[derive(CgpData)]` expansion.
#[derive(Debug, PartialEq, CgpData)]
pub enum TriangleOnly {
    Triangle(Triangle),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum ShapePlus {
    Triangle(Triangle),
    Rectangle(Rectangle),
    Circle(Circle),
}

#[derive(Debug, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, PartialEq)]
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}

#[test]
fn test_shape_area() {
    let shape = Shape::Circle(Circle { radius: 5.0 });

    let _area = match shape
        .to_extractor() // PartialShape<IsPresent, IsPresent>
        .extract_field(PhantomData::<Symbol!("Circle")>)
    {
        Ok(circle) => PI * circle.radius * circle.radius,
        // PartialShape<IsVoid, IsPresent>
        Err(remainder) => {
            let rectangle = remainder
                .extract_field(PhantomData::<Symbol!("Rectangle")>)
                .finalize_extract_result();

            rectangle.width * rectangle.height
        }
    };
}

#[test]
fn test_shape_upcast() {
    let shape = Shape::Circle(Circle { radius: 5.0 });
    let shape_plus = shape.upcast(PhantomData::<ShapePlus>);
    assert_eq!(shape_plus, ShapePlus::Circle(Circle { radius: 5.0 }));
}

#[test]
fn test_shape_downcast() {
    let shape = ShapePlus::Circle(Circle { radius: 5.0 });
    assert_eq!(
        shape.downcast(PhantomData::<Shape>).ok(),
        Some(Shape::Circle(Circle { radius: 5.0 }))
    );

    let shape_plus = ShapePlus::Triangle(Triangle {
        base: 3.0,
        height: 4.0,
    });

    let _area = match shape_plus.downcast(PhantomData::<Shape>) {
        Ok(shape) => match shape {
            Shape::Circle(circle) => PI * circle.radius * circle.radius,
            Shape::Rectangle(rectangle) => rectangle.width * rectangle.height,
        },
        // PartialShapePlus<IsPresent, IsVoid, IsVoid>
        Err(remainder) => {
            let TriangleOnly::Triangle(triangle) = remainder
                .downcast_fields(PhantomData::<TriangleOnly>)
                .finalize_extract_result();
            triangle.base * triangle.height / 2.0
        }
    };
}
