//! The expansion of a function without `self` whose implicit argument has a source.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp_macro_test_util::snapshot_cgp_fn;

// Shows: the trait's method takes the regular argument alone, and the impl bounds `Request` and
// not `Self`.
snapshot_cgp_fn! {
    #[cgp_fn]
    pub fn name_length<Request>(request: &Request, #[implicit(in request)] name: &str) -> usize {
        name.len()
    }

    expand_name_length(output) {
        insta::assert_snapshot!(output, @"
        ///The trait for the `name_length` operation.
        pub trait NameLength<Request> {
            ///The `name_length` operation.
            fn name_length(request: &Request) -> usize;
        }
        impl<__Context__, Request> NameLength<Request> for __Context__
        where
            Request: HasField<
                Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                Value: ::core::convert::AsRef<str> + 'static,
            >,
        {
            fn name_length(request: &Request) -> usize {
                let name: &str = ::core::convert::AsRef::as_ref(
                    HasField::get_field(
                        request,
                        ::core::marker::PhantomData::<
                            Symbol<4, Chars<'n', Chars<'a', Chars<'m', Chars<'e', Nil>>>>>,
                        >,
                    ),
                );
                name.len()
            }
        }
        ");
    }
}
