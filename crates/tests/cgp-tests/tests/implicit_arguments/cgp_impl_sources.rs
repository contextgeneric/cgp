//! The expansion of a `#[cgp_impl]` provider whose methods read one field from arguments with
//! different names.
//!
//! See cgp-knowledge-base/cgp/reference/attributes/implicit.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_impl;

#[cgp_component(RequestReader)]
pub trait CanReadRequest<Request> {
    fn count(&self, request: &Request) -> u32;
    fn total(&self, first: &Request, scale: u32) -> u32;
}

// Shows: the bound on `Self` comes first, and the field `count`, which both methods read from a
// `&Request`, has one bound; each method reads from its own argument.
snapshot_cgp_impl! {
    #[cgp_impl(new ReadCounts)]
    impl<Request> RequestReader<Request> {
        fn count(&self, request: &Request, #[implicit(in request)] count: u32) -> u32 {
            count
        }

        fn total(
            &self,
            first: &Request,
            scale: u32,
            #[implicit(in first)] count: u32,
            #[implicit] offset: &u32,
        ) -> u32 {
            count * scale + offset
        }
    }

    expand_read_counts(output) {
        insta::assert_snapshot!(output, @"
        impl<__Context__, Request> RequestReader<__Context__, Request> for ReadCounts
        where
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'o', Chars<'f', Chars<'f', Chars<'s', Chars<'e', Chars<'t', Nil>>>>>>,
                >,
                Value = u32,
            >,
            CopyField: ValueGetter<
                Request,
                Symbol<5, Chars<'c', Chars<'o', Chars<'u', Chars<'n', Chars<'t', Nil>>>>>>,
                Value = u32,
            >,
        {
            fn count(__context__: &__Context__, request: &Request) -> u32 {
                let count: u32 = <CopyField as ValueGetter<
                    Request,
                    Symbol<5, Chars<'c', Chars<'o', Chars<'u', Chars<'n', Chars<'t', Nil>>>>>>,
                >>::get_value(request, ::core::marker::PhantomData);
                count
            }
            fn total(__context__: &__Context__, first: &Request, scale: u32) -> u32 {
                let count: u32 = <CopyField as ValueGetter<
                    Request,
                    Symbol<5, Chars<'c', Chars<'o', Chars<'u', Chars<'n', Chars<'t', Nil>>>>>>,
                >>::get_value(first, ::core::marker::PhantomData);
                let offset: &u32 = HasField::get_field(
                    __context__,
                    ::core::marker::PhantomData::<
                        Symbol<
                            6,
                            Chars<
                                'o',
                                Chars<'f', Chars<'f', Chars<'s', Chars<'e', Chars<'t', Nil>>>>>,
                            >,
                        >,
                    >,
                );
                count * scale + offset
            }
        }
        impl<__Context__, Request> IsProviderFor<RequestReaderComponent, __Context__, (Request)>
        for ReadCounts
        where
            __Context__: HasField<
                Symbol<
                    6,
                    Chars<'o', Chars<'f', Chars<'f', Chars<'s', Chars<'e', Chars<'t', Nil>>>>>>,
                >,
                Value = u32,
            >,
            CopyField: ValueGetter<
                Request,
                Symbol<5, Chars<'c', Chars<'o', Chars<'u', Chars<'n', Chars<'t', Nil>>>>>>,
                Value = u32,
            >,
        {}
        ///Provider `ReadCounts` for [`RequestReader`].
        pub struct ReadCounts;
        ");
    }
}
