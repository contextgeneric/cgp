//! `#[use_type]` with a *local alias* in a `#[cgp_fn]`:
//! `#[use_type(HasScalarType.{Scalar as S})]`.
//!
//! The `{Scalar as S}` form imports the abstract type under the short name `S`,
//! which the function body and `where` clause then use freely; the expansion
//! rewrites every `S` to `<Self as HasScalarType>::Scalar`. This is the
//! `#[use_type]` counterpart to `use_type_fn_extend`. The `#[cgp_fn]` snapshot is
//! kept because the abstract-type rewrite is the point; `#[cgp_type]` scaffolding
//! is written plainly.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md and
//! cgp-knowledge-base/cgp/concepts/abstract-types.md.

use std::ops::Mul;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(HasScalarType.{Scalar as S})]
    pub fn rectangle_area(&self, #[implicit] width: S, #[implicit] height: S) -> S
    where
        S: Mul<Output = S> + Copy,
    {
        let res: S = width * height;
        res
    }

    expand_rectangle_area(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `rectangle_area` operation.
        pub trait RectangleArea: HasScalarType {
            ///The `rectangle_area` operation.
            fn rectangle_area(&self) -> <Self as HasScalarType>::Scalar;
        }
        impl<__Context__> RectangleArea for __Context__
        where
            <Self as HasScalarType>::Scalar: Mul<Output = <Self as HasScalarType>::Scalar>
                + Copy,
            CopyField: ValueGetter<
                Self,
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = <Self as HasScalarType>::Scalar,
            >,
            CopyField: ValueGetter<
                Self,
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = <Self as HasScalarType>::Scalar,
            >,
            Self: HasScalarType,
        {
            fn rectangle_area(&self) -> <Self as HasScalarType>::Scalar {
                let width: <Self as HasScalarType>::Scalar = <CopyField as ValueGetter<
                    Self,
                    Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                >>::get_value(self, ::core::marker::PhantomData);
                let height: <Self as HasScalarType>::Scalar = <CopyField as ValueGetter<
                    Self,
                    Symbol<
                        6,
                        Chars<
                            'h',
                            Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>,
                        >,
                    >,
                >>::get_value(self, ::core::marker::PhantomData);
                let res: <Self as HasScalarType>::Scalar = width * height;
                res
            }
        }
        ")
    }
}
