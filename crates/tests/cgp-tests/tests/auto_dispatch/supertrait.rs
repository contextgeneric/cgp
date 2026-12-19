//! A dispatch trait with a supertrait.
//!
//! The blanket impl requires the trait's supertraits of the enum, so the enum
//! must provide them. Here the supertrait is itself a dispatch trait, so the enum
//! gets it through that trait's own blanket impl, and the subtrait's per-payload
//! impls can call the supertrait's method.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

pub struct Circle;

pub struct Square;

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

#[cgp_auto_dispatch]
pub trait HasName {
    fn name(&self) -> &'static str;
}

// Shows: the supertrait `HasName` as a bound on `__Variants__` in the blanket impl.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanGreet: HasName {
        fn greet(&self) -> String;
    }

    expand_supertrait(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanGreet: HasName {
            fn greet(&self) -> String;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanGreet__greet<'__a__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__) -> String;
        }
        impl<
            '__a__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanGreet__greet<'__a__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: CanGreet,
            __Rest__: __CgpDispatchWalk__CanGreet__greet<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> String {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanGreet>::greet(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanGreet__greet<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<'__a__, __Extractor__> __CgpDispatchWalk__CanGreet__greet<'__a__, __Extractor__>
        for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> String {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanGreet for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanGreet__greet<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
            __Variants__: HasName,
        {
            fn greet(&self) -> String {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanGreet__greet<
                    '_,
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(self))
            }
        }
        ")
    }
}

impl HasName for Circle {
    fn name(&self) -> &'static str {
        "circle"
    }
}

impl HasName for Square {
    fn name(&self) -> &'static str {
        "square"
    }
}

impl CanGreet for Circle {
    fn greet(&self) -> String {
        format!("hello, {}", self.name())
    }
}

impl CanGreet for Square {
    fn greet(&self) -> String {
        format!("hi, {}", self.name())
    }
}

// Property: for all variants `Shape::V(p)`, `Shape::V(p).greet() == p.greet()`, where
//   `p.greet()` calls the supertrait's method on `p`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
#[test]
fn subtrait_call_returns_the_held_variants_result() {
    assert_eq!(
        Shape::Circle(Circle).greet(),
        "hello, circle",
        "the first variant"
    );
    assert_eq!(
        Shape::Square(Square).greet(),
        "hi, square",
        "the last variant"
    );
}
