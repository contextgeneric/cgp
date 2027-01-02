//! Canonical expansion of `#[derive_dyn_dispatch]` on a `#[cgp_component]` trait. The snapshot pins
//! only the items of the attribute, through the `only: [...]` view.
//!
//! See cgp-knowledge-base/cgp/implementation/asts/attributes/derive_dyn_dispatch.md.

use core::fmt::Debug;

use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_component;

pub trait CanMeasure<Value> {
    fn measure(&self, value: &Value) -> usize;
}

// Shows: the dyn trait has no parameter for the dispatched type, has that type's bound as its
// supertrait, and keeps `HasErrorType` and no bound that names the type; each dyn method has the
// value as `self` and the context next; the blanket impl calls the consumer trait; the provider
// impl calls the dyn method on the target of `Deref`; every call is qualified; the `IsProviderFor`
// impl has the bounds of the provider impl.
snapshot_cgp_component! {
    #[cgp_component(Checker)]
    #[derive_dyn_dispatch]
    #[use_type(HasErrorType.Error)]
    pub trait CanCheck<Value: Debug, Pattern: Debug + PartialEq<Value>>: CanMeasure<Value> {
        type Output;

        fn check(
            &self,
            pattern: &Pattern,
            #[dispatch] value: &Value,
        ) -> Result<Self::Output, Error>;
    }

    expand_checker(output, only: ["DynDispatch", "UseDynDispatch"]) {
        insta::assert_snapshot!(output, @"
        ///Dyn-compatible trait for the values that a context can pass to [`CanCheck`]. A context wires [`CheckerComponent`] to `UseDynDispatch` for a pointer to a trait object of it, such as a `Box`.
        pub trait DynDispatchChecker<__Context__, Pattern>: Debug
        where
            Pattern: Debug,
            __Context__: HasErrorType,
        {
            type Output;
            fn dyn_check(
                &self,
                __context__: &__Context__,
                pattern: &Pattern,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error>;
        }
        impl<__Context__, Value, Pattern> DynDispatchChecker<__Context__, Pattern> for Value
        where
            Value: Debug,
            Pattern: Debug + PartialEq<Value>,
            __Context__: CanMeasure<Value> + HasErrorType,
            __Context__: CanCheck<Value, Pattern>,
        {
            type Output = <__Context__ as CanCheck<Value, Pattern>>::Output;
            fn dyn_check(
                &self,
                __context__: &__Context__,
                pattern: &Pattern,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <__Context__ as CanCheck<Value, Pattern>>::check(__context__, pattern, self)
            }
        }
        impl<
            __Context__,
            Value: Debug,
            Pattern: Debug + PartialEq<Value>,
        > Checker<__Context__, Value, Pattern> for UseDynDispatch
        where
            __Context__: CanMeasure<Value> + HasErrorType,
            Value: ::core::ops::Deref<Target: DynDispatchChecker<__Context__, Pattern>>,
        {
            type Output = <<Value as ::core::ops::Deref>::Target as DynDispatchChecker<
                __Context__,
                Pattern,
            >>::Output;
            fn check(
                __context__: &__Context__,
                pattern: &Pattern,
                value: &Value,
            ) -> Result<Self::Output, <__Context__ as HasErrorType>::Error> {
                <<Value as ::core::ops::Deref>::Target as DynDispatchChecker<
                    __Context__,
                    Pattern,
                >>::dyn_check(::core::ops::Deref::deref(value), __context__, pattern)
            }
        }
        impl<
            __Context__,
            Value: Debug,
            Pattern: Debug + PartialEq<Value>,
        > IsProviderFor<CheckerComponent, __Context__, (Value, Pattern)> for UseDynDispatch
        where
            __Context__: CanMeasure<Value> + HasErrorType,
            Value: ::core::ops::Deref<Target: DynDispatchChecker<__Context__, Pattern>>,
        {}
        ")
    }
}
