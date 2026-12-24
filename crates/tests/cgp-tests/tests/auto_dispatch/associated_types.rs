//! `#[cgp_auto_dispatch]` on a trait with associated types, which every payload must give alike.
//!
//! A hidden helper trait reads each type from the first variant, each walk step requires the
//! payload to give the same type, and the blanket impl sets the type to the helper's. The
//! methods name the type as `Self::Unit` and as `<Self as HasUnit>::Unit`. A payload that gives
//! another type fails to compile, a case that belongs in `cargo-cgp`'s UI fixtures, as
//! `crates/tests/README.md` sets for an accepted input whose expansion fails.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_auto_dispatch.md.

use core::fmt::Display;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

use super::types::{Bar, Foo, FooBar};

// Shows: the helper trait `__CgpDispatchType__HasUnit__Unit` with its `Either` impl, its
// parameter `__Unit__` in the walk, `__Value__: HasUnit<Unit = __Unit__>` in each step, and
// `type Unit = __Unit__` in the blanket impl, with `__Unit__: Display` from the type's bound.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait HasUnit {
        type Unit: Display;

        fn unit(&self) -> Self::Unit;

        fn unit_qualified(&self) -> <Self as HasUnit>::Unit;
    }

    expand_associated_type(output) {
        insta::assert_snapshot!(output, @"
        pub trait HasUnit {
            type Unit: Display;
            fn unit(&self) -> Self::Unit;
            fn unit_qualified(&self) -> <Self as HasUnit>::Unit;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchType__HasUnit__Unit {
            type Unit;
        }
        impl<__Tag__, __Value__, __Rest__> __CgpDispatchType__HasUnit__Unit
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: HasUnit,
        {
            type Unit = <__Value__ as HasUnit>::Unit;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__> {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__;
        }
        impl<
            '__a__,
            __Extractor__,
            __Unit__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: HasUnit<Unit = __Unit__>,
            __Rest__: __CgpDispatchWalk__HasUnit__unit<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                __Unit__,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as HasUnit>::unit(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__HasUnit__unit<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                            __Unit__,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __Extractor__,
            __Unit__,
        > __CgpDispatchWalk__HasUnit__unit<'__a__, __Extractor__, __Unit__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__HasUnit__unit_qualified<'__a__, __Extractor__, __Unit__> {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__;
        }
        impl<
            '__a__,
            __Extractor__,
            __Unit__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__HasUnit__unit_qualified<'__a__, __Extractor__, __Unit__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: HasUnit<Unit = __Unit__>,
            __Rest__: __CgpDispatchWalk__HasUnit__unit_qualified<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                __Unit__,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as HasUnit>::unit_qualified(__value__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__HasUnit__unit_qualified<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                            __Unit__,
                        >>::dispatch(__remainder__)
                    }
                }
            }
        }
        impl<
            '__a__,
            __Extractor__,
            __Unit__,
        > __CgpDispatchWalk__HasUnit__unit_qualified<'__a__, __Extractor__, __Unit__> for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__) -> __Unit__ {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__, __Unit__> HasUnit for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            <__Variants__ as HasFields>::Fields: __CgpDispatchType__HasUnit__Unit<
                Unit = __Unit__,
            >,
            __Unit__: Display,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasUnit__unit<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
                __Unit__,
            >,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__HasUnit__unit_qualified<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
                __Unit__,
            >,
        {
            type Unit = __Unit__;
            fn unit(&self) -> Self::Unit {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasUnit__unit<
                    '_,
                    _,
                    __Unit__,
                >>::dispatch(HasExtractorRef::extractor_ref(self))
            }
            fn unit_qualified(&self) -> <Self as HasUnit>::Unit {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__HasUnit__unit_qualified<
                    '_,
                    _,
                    __Unit__,
                >>::dispatch(HasExtractorRef::extractor_ref(self))
            }
        }
        ")
    }
}

impl HasUnit for Foo {
    type Unit = &'static str;

    fn unit(&self) -> &'static str {
        "cm"
    }

    fn unit_qualified(&self) -> &'static str {
        "cm qualified"
    }
}

impl HasUnit for Bar {
    type Unit = &'static str;

    fn unit(&self) -> &'static str {
        "mm"
    }

    fn unit_qualified(&self) -> &'static str {
        "mm qualified"
    }
}

/// Requires `FooBar`'s `Unit` to be the type its payloads give.
fn unit_of(value: &FooBar) -> &'static str {
    value.unit()
}

#[cgp_auto_dispatch]
pub trait HasMeasure {
    type Value: Copy + Into<f64>;

    type Label;

    fn value(&self) -> Self::Value;

    fn label(&self) -> Self::Label;
}

impl HasMeasure for Foo {
    type Value = u8;

    type Label = String;

    fn value(&self) -> u8 {
        1
    }

    fn label(&self) -> String {
        "foo".to_owned()
    }
}

impl HasMeasure for Bar {
    type Value = u8;

    type Label = String;

    fn value(&self) -> u8 {
        2
    }

    fn label(&self) -> String {
        "bar".to_owned()
    }
}

/// Uses the bound that the trait states on `Value`, through the enum's impl.
fn as_float<T: HasMeasure>(value: &T) -> f64 {
    value.value().into()
}

// Property: for all variants `FooBar::V(p)` whose payloads give one `Unit`, `FooBar`'s `Unit` is
//   that type, and `unit` and `unit_qualified` on `FooBar::V(p)` return what they return on `p`.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn shared_associated_type_reads_the_held_variants_value() {
    assert_eq!(unit_of(&FooBar::Foo(Foo)), "cm", "unit on Foo");
    assert_eq!(unit_of(&FooBar::Bar(Bar)), "mm", "unit on Bar");
    assert_eq!(
        FooBar::Foo(Foo).unit_qualified(),
        "cm qualified",
        "qualified on Foo"
    );
    assert_eq!(
        FooBar::Bar(Bar).unit_qualified(),
        "mm qualified",
        "qualified on Bar"
    );
}

// Concern: an associated type named `Value` would take the parameter `__Value__`, which each walk
//   step already declares for the payload.
// Handled: the walk names an associated type's parameter apart from its own parameters, as
//   `__Value1__` here.
// Property: for all variants `FooBar::V(p)`, each of the trait's two associated types is the
//   payloads' own, and a bound that the trait states on one holds for the enum's.
// Relies on: `#[derive(CgpVariant)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Bar` is `FooBar`'s second variant, so its calls miss the walk's first step.
#[test]
fn bounded_associated_types_follow_the_payloads() {
    assert_eq!(
        as_float(&FooBar::Foo(Foo)),
        1.0,
        "value on Foo, through `Into<f64>`"
    );
    assert_eq!(
        as_float(&FooBar::Bar(Bar)),
        2.0,
        "value on Bar, through `Into<f64>`"
    );
    assert_eq!(FooBar::Foo(Foo).label(), "foo", "label on Foo");
    assert_eq!(FooBar::Bar(Bar).label(), "bar", "label on Bar");
}
