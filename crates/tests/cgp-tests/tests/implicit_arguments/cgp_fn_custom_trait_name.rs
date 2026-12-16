//! `#[cgp_fn(CustomName)]` overrides the generated trait name, with two
//! `#[implicit]` `f64` arguments copied from the context.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_fn.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn(CanCalculateRectangleArea)]
    pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }

    expand_rectangle_area(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `rectangle_area` operation.
        pub trait CanCalculateRectangleArea {
            ///The `rectangle_area` operation.
            fn rectangle_area(&self) -> f64;
        }
        impl<__Context__> CanCalculateRectangleArea for __Context__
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

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub trait CheckRectangle: CanCalculateRectangleArea {}
impl CheckRectangle for Rectangle {}
