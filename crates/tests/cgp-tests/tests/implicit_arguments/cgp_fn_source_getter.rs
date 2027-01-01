//! The expansion of a getter with a source, `#[implicit(CloneField in request)]`.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::core::field::impls::CloneField;
use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: `Request` stands in the getter's `Context` position, in the predicate and in the read,
// and the read borrows the source, which the function takes by value.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn request_name<Request>(
        &self,
        request: Request,
        #[implicit(CloneField in request)] name: String,
    ) -> String {
        name
    }

    expand_request_name(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `request_name` operation.
        pub trait RequestName<Request> {
            ///The `request_name` operation.
            fn request_name(&self, request: Request) -> String;
        }
        impl<__Context__, Request> RequestName<Request> for __Context__
        where
            CloneField: ValueGetter<
                Request,
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value = String,
            >,
        {
            fn request_name(&self, request: Request) -> String {
                let name: String = <CloneField as ValueGetter<
                    Request,
                    Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                >>::get_value(&request, ::core::marker::PhantomData);
                name
            }
        }
        ");
    }
}
