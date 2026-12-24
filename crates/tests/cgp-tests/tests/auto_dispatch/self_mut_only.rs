//! `#[cgp_auto_dispatch]` on a `&mut self` method with no extra arguments.
//!
//! The blanket impl walks a `&mut FooBar` reference's variants and calls the
//! held payload's own impl of `CanCall` on an exclusive borrow of it.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

use super::types::{Bar, Foo, FooBar};

// Shows: a mutable receiver: a walk over `'__a__` and `HasExtractorMut`, and a
// `for<'__a__>` bound in the blanket impl.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanCall {
        fn call(&mut self) -> &'static str;
    }

    expand_self_mut_only(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanCall {
            fn call(&mut self) -> &'static str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__) -> &'static str;
        }
        impl<
            '__a__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ mut __Value__>,
            __Value__: CanCall,
            __Rest__: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> &'static str {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanCall>::call(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanCall__call<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<'__a__, __Extractor__> __CgpDispatchWalk__CanCall__call<'__a__, __Extractor__>
        for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> &'static str {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanCall for __Variants__
        where
            __Variants__: HasFields + HasExtractorMut,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanCall__call<
                '__a__,
                <__Variants__ as HasExtractorMut>::ExtractorMut<'__a__>,
            >,
        {
            fn call(&mut self) -> &'static str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanCall__call<
                    '_,
                    _,
                >>::dispatch(HasExtractorMut::extractor_mut(self))
            }
        }
        ")
    }
}

impl CanCall for Foo {
    fn call(&mut self) -> &'static str {
        "foo"
    }
}

impl CanCall for Bar {
    fn call(&mut self) -> &'static str {
        "bar"
    }
}

pub trait CheckCanCallFooBar: CanCall {}
impl CheckCanCallFooBar for FooBar {}

// Property: for all variants `FooBar::V(p)`, `FooBar::V(p).call() == p.call()`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn mutable_call_returns_the_held_variants_result() {
    assert_eq!(FooBar::Foo(Foo).call(), "foo", "the first variant");
    assert_eq!(FooBar::Bar(Bar).call(), "bar", "the last variant");
}
