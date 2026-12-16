//! `#[use_type]` chaining an imported associated type into a *nested* foreign type
//! source, with type-equality, in a `#[cgp_fn]`:
//! `#[use_type(HasTypes.Types, HasScalarType.{Scalar = f64} in Types)]`.
//!
//! `HasTypes::Types` imports the abstract `Types` from `Self`, then
//! `HasScalarType.{Scalar = f64} in Types` resolves `Scalar` against *that*
//! imported type and pins it to `f64`, so the bare `Scalar` alias rewrites to the
//! two-hop `<<Self as HasTypes>::Types as HasScalarType>::Scalar` and the impl
//! gains `<Self as HasTypes>::Types: HasScalarType<Scalar = f64>`. The `#[cgp_fn]`
//! snapshot is kept for the rewrite; both `#[cgp_type]` traits are written plainly.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/use_type.md and
//! cgp-knowledge-base/cgp/concepts/abstract-types.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_fn;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_type]
pub trait HasTypes {
    type Types: HasScalarType;
}

// Shows: each owned argument has a `CopyField: ValueGetter<Self, Tag, Value = T>`
// predicate and a `get_value` binding, and the bare reference arguments beside it keep
// their joined `HasField` bound.
snapshot_cgp_fn! {
    #[cgp_fn]
    #[use_type(
        HasTypes.Types,
        HasScalarType.{Scalar = f64} in Types,
    )]
    pub fn rectangle_area(&self, #[implicit] width: Scalar, #[implicit] height: Scalar) -> Scalar {
        let res: f64 = width * height;
        res
    }

    expand_rectangle_area(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `rectangle_area` operation.
        pub trait RectangleArea: HasTypes
        where
            <Self as HasTypes>::Types: HasScalarType,
        {
            ///The `rectangle_area` operation.
            fn rectangle_area(&self) -> <<Self as HasTypes>::Types as HasScalarType>::Scalar;
        }
        impl<__Context__> RectangleArea for __Context__
        where
            CopyField: ValueGetter<
                Self,
                Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                Value = <<Self as HasTypes>::Types as HasScalarType>::Scalar,
            >,
            CopyField: ValueGetter<
                Self,
                Symbol<
                    6,
                    Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>>,
                >,
                Value = <<Self as HasTypes>::Types as HasScalarType>::Scalar,
            >,
            Self: HasTypes,
            <Self as HasTypes>::Types: HasScalarType<Scalar = f64>,
        {
            fn rectangle_area(&self) -> <<Self as HasTypes>::Types as HasScalarType>::Scalar {
                let width: <<Self as HasTypes>::Types as HasScalarType>::Scalar = <CopyField as ValueGetter<
                    Self,
                    Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<'h', Nil>>>>>>,
                >>::get_value(self, ::core::marker::PhantomData);
                let height: <<Self as HasTypes>::Types as HasScalarType>::Scalar = <CopyField as ValueGetter<
                    Self,
                    Symbol<
                        6,
                        Chars<
                            'h',
                            Chars<'e', Chars<'i', Chars<'g', Chars<'h', Chars<'t', Nil>>>>>,
                        >,
                    >,
                >>::get_value(self, ::core::marker::PhantomData);
                let res: f64 = width * height;
                res
            }
        }
        ")
    }
}
