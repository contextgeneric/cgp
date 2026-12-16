//! One `#[cgp_fn]` trait calling another through a `where Self: …` bound.
//!
//! `scaled_rectangle_area` depends on `RectangleArea` (an impl-side dependency
//! stated as an explicit `where` clause) and calls `self.rectangle_area()`. The
//! snapshots show both generated traits and how the dependency lands on the impl.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    expand_rectangle_area(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `rectangle_area` operation.
        pub trait RectangleArea {
            ///The `rectangle_area` operation.
            fn rectangle_area(&self) -> f64;
        }
        impl<__Context__> RectangleArea for __Context__
        where
            CopyField: ValueGetter<
                Self,
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = f64,
            >,
            CopyField: ValueGetter<
                Self,
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = f64,
            >,
        {
            fn rectangle_area(&self) -> f64 {
                let width: f64 = <CopyField as ValueGetter<
                    Self,
                    Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                >>::get_value(self, ::core::marker::PhantomData);
                let height: f64 = <CopyField as ValueGetter<
                    Self,
                    Symbol<
                        6,
                        Chars<
                            'h',
                            Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>,
                        >,
                    >,
                >>::get_value(self, ::core::marker::PhantomData);
                width * height
            }
        }
        ")
    }
}

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64
    where
        Self: RectangleArea,
    {
        self.rectangle_area() * scale_factor * scale_factor
    }

    expand_scaled_rectangle_area(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `scaled_rectangle_area` operation.
        pub trait ScaledRectangleArea {
            ///The `scaled_rectangle_area` operation.
            fn scaled_rectangle_area(&self) -> f64;
        }
        impl<__Context__> ScaledRectangleArea for __Context__
        where
            Self: RectangleArea,
            CopyField: ValueGetter<
                Self,
                Symbol<
                    12,
                    Chars<
                        's',
                        Chars<
                            'c',
                            Chars<
                                'a',
                                Chars<
                                    'l',
                                    Chars<
                                        'e',
                                        Chars<
                                            '_',
                                            Chars<
                                                'f',
                                                Chars<
                                                    'a',
                                                    Chars<'c', Chars<'t', Chars<'o', Chars<'r', Nil>>>>,
                                                >,
                                            >,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >,
                Value = f64,
            >,
        {
            fn scaled_rectangle_area(&self) -> f64 {
                let scale_factor: f64 = <CopyField as ValueGetter<
                    Self,
                    Symbol<
                        12,
                        Chars<
                            's',
                            Chars<
                                'c',
                                Chars<
                                    'a',
                                    Chars<
                                        'l',
                                        Chars<
                                            'e',
                                            Chars<
                                                '_',
                                                Chars<
                                                    'f',
                                                    Chars<
                                                        'a',
                                                        Chars<'c', Chars<'t', Chars<'o', Chars<'r', Nil>>>>,
                                                    >,
                                                >,
                                            >,
                                        >,
                                    >,
                                >,
                            >,
                        >,
                    >,
                >>::get_value(self, ::core::marker::PhantomData);
                self.rectangle_area() * scale_factor * scale_factor
            }
        }
        ")
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

pub trait CheckRectangle: ScaledRectangleArea {}
impl CheckRectangle for Rectangle {}
