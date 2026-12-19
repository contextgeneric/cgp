//! Dispatch methods whose signatures elide lifetimes, at any depth.
//!
//! The walk keeps each method's signature, so the compiler's elision rules read
//! it as they read the trait: every elided input lifetime stays elided and
//! distinct. Under a borrowed receiver, an elided output lifetime is the
//! receiver's, which the walk names `'__a__`, so a borrow returned from `&self`
//! outlives a shorter-lived argument, as the trait's own signature promises. A
//! reference nested in the output, such as `Option<&str>`, takes `'__a__` too,
//! while a `Fn(&str)` bound keeps the lifetime it binds itself. Under a by-value
//! `self`, the extractor carries no lifetime, so an elided output takes the one
//! lifetime the arguments use.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_auto_dispatch.md.

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_auto_dispatch;

pub struct Circle {
    pub name: String,
}

pub struct Square {
    pub name: String,
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Square(Square),
}

// Shows: an elided return tied to the walk's `'__a__`, with the arguments'
// lifetimes left elided.
snapshot_cgp_auto_dispatch! {
    #[cgp_auto_dispatch]
    pub trait CanLabel {
        fn label(&self, suffix: &str) -> &str;
    }

    expand_distinct_elided_lifetimes(output) {
        insta::assert_snapshot!(output, @"
        pub trait CanLabel {
            fn label(&self, suffix: &str) -> &str;
        }
        #[doc(hidden)]
        #[allow(non_camel_case_types)]
        pub trait __CgpDispatchWalk__CanLabel__label<'__a__, __Extractor__> {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: &str) -> &'__a__ str;
        }
        impl<
            '__a__,
            __Extractor__,
            __Tag__,
            __Value__,
            __Rest__,
        > __CgpDispatchWalk__CanLabel__label<'__a__, __Extractor__>
        for Either<Field<__Tag__, __Value__>, __Rest__>
        where
            __Value__: '__a__,
            __Extractor__: ExtractField<__Tag__, Value = &'__a__ __Value__>,
            __Value__: CanLabel,
            __Rest__: __CgpDispatchWalk__CanLabel__label<
                '__a__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >,
        {
            fn dispatch(__arg_0__: __Extractor__, __arg_1__: &str) -> &'__a__ str {
                match ExtractField::extract_field(
                    __arg_0__,
                    ::core::marker::PhantomData::<__Tag__>,
                ) {
                    ::core::result::Result::Ok(__value__) => {
                        <__Value__ as CanLabel>::label(__value__, __arg_1__)
                    }
                    ::core::result::Result::Err(__remainder__) => {
                        <__Rest__ as __CgpDispatchWalk__CanLabel__label<
                            '__a__,
                            <__Extractor__ as ExtractField<__Tag__>>::Remainder,
                        >>::dispatch(__remainder__, __arg_1__)
                    }
                }
            }
        }
        impl<'__a__, __Extractor__> __CgpDispatchWalk__CanLabel__label<'__a__, __Extractor__>
        for Void
        where
            __Extractor__: FinalizeExtract,
        {
            fn dispatch(__arg_0__: __Extractor__, _: &str) -> &'__a__ str {
                FinalizeExtract::finalize_extract(__arg_0__)
            }
        }
        impl<__Variants__> CanLabel for __Variants__
        where
            __Variants__: HasFields + HasExtractorRef,
            for<'__a__> <__Variants__ as HasFields>::Fields: __CgpDispatchWalk__CanLabel__label<
                '__a__,
                <__Variants__ as HasExtractorRef>::ExtractorRef<'__a__>,
            >,
        {
            fn label(&self, __arg_1__: &str) -> &str {
                <<__Variants__ as HasFields>::Fields as __CgpDispatchWalk__CanLabel__label<
                    '_,
                    _,
                >>::dispatch(HasExtractorRef::extractor_ref(self), __arg_1__)
            }
        }
        ")
    }
}

#[cgp_auto_dispatch]
pub trait CanFind {
    fn find(&self, key: Option<&str>) -> Option<&str>;
}

#[cgp_auto_dispatch]
pub trait CanPick {
    fn pick(self, fallback: &str) -> &str;
}

#[cgp_auto_dispatch]
pub trait CanMeasure {
    fn measure(&self, measure: &dyn Fn(&str) -> usize) -> usize;
}

impl CanLabel for Circle {
    fn label(&self, _suffix: &str) -> &str {
        &self.name
    }
}

impl CanLabel for Square {
    fn label(&self, _suffix: &str) -> &str {
        &self.name
    }
}

impl CanFind for Circle {
    fn find(&self, key: Option<&str>) -> Option<&str> {
        key.map(|_| self.name.as_str())
    }
}

impl CanFind for Square {
    fn find(&self, _key: Option<&str>) -> Option<&str> {
        None
    }
}

impl CanPick for Circle {
    fn pick(self, fallback: &str) -> &str {
        fallback
    }
}

impl CanPick for Square {
    fn pick(self, fallback: &str) -> &str {
        fallback
    }
}

impl CanMeasure for Circle {
    fn measure(&self, measure: &dyn Fn(&str) -> usize) -> usize {
        measure(&self.name)
    }
}

impl CanMeasure for Square {
    fn measure(&self, measure: &dyn Fn(&str) -> usize) -> usize {
        measure(&self.name)
    }
}

// Property: for all variants `Shape::V(p)`, each method on `Shape::V(p)` returns what it
//   returns on `p`, and a borrow returned from `&self` lives as long as the enum, not as
//   long as a borrowed argument.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Square` is `Shape`'s second variant, so its calls miss the walk's first step.
#[test]
fn elided_lifetimes_keep_the_traits_elision() {
    let shape = Shape::Circle(Circle {
        name: "circle".to_owned(),
    });

    // The returned borrow comes from `shape`, so it outlives `suffix`.
    let label = {
        let suffix = String::from("!");
        shape.label(&suffix)
    };
    assert_eq!(label, "circle");

    assert_eq!(shape.find(Some("key")), Some("circle"));
    assert_eq!(shape.measure(&|name| name.len()), 6);

    let square = Shape::Square(Square {
        name: "square".to_owned(),
    });

    let label = {
        let suffix = String::from("!");
        square.label(&suffix)
    };
    assert_eq!(label, "square");

    assert_eq!(square.find(Some("key")), None);
    assert_eq!(square.measure(&|name| name.len()), 6);
    assert_eq!(square.pick("fallback"), "fallback");
    assert_eq!(
        Shape::Circle(Circle {
            name: "circle".to_owned()
        })
        .pick("fallback"),
        "fallback"
    );
}
