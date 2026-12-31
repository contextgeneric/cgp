//! `#[cgp_auto_getter]` with a self-referential associated-type bound
//! (`Scalar: Mul<Output = Self::Scalar>`): the bound survives onto the generated
//! blanket impl with `Self::Scalar` rewritten to the inferred type parameter.
//!
//! See cgp-knowledge-base/cgp/reference/macros/cgp_auto_getter.md.

use core::ops::Mul;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_getter;

snapshot_cgp_auto_getter! {
    #[cgp_auto_getter]
    pub trait HasScalarType {
        type Scalar: Mul<Output = Self::Scalar> + Clone;

        fn scalar(&self) -> &Self::Scalar;
    }

    expand_has_scalar_type(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasScalarType {
            type Scalar: Mul<Output = Self::Scalar> + Clone;
            fn scalar(&self) -> &Self::Scalar;
        }
        impl<__Context__, __Type__> HasScalarType for __Context__
        where
            __Type__: Mul<Output = __Type__> + Clone,
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'s', Chars<'c', Chars<'a', Chars<'l', Chars<'a', Chars<'r', Nil>>>>>>,
                >,
                Value = __Type__,
            >,
        {
            type Scalar = __Type__;
            fn scalar(&self) -> &Self::Scalar {
                HasField::get_field(
                    self,
                    ::core::marker::PhantomData::<
                        Symbol<
                            6,
                            Chars<
                                's',
                                Chars<'c', Chars<'a', Chars<'l', Chars<'a', Chars<'r', Nil>>>>>,
                            >,
                        >,
                    >,
                )
            }
        }
        ")
    }
}

#[derive(HasField)]
pub struct App {
    pub scalar: f64,
}

#[test]
fn test_auto_getter_scalar() {
    let app = App { scalar: 2.0 };

    assert_eq!(*app.scalar(), 2.0);
}
