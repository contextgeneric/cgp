//! `#[cgp_producer]` with an explicit name, an omitted return type, and a
//! `Result` return type.
//!
//! An explicit name replaces the PascalCase default. An omitted return type is
//! `()`. A return type written `Result<T, E>` selects `PromoteTryProducer`, so the
//! fallible members propagate its error, as they do for a computer. Any other
//! type is a plain value, a qualified `Result` included.
//!
//! See cgp-knowledge-base/cgp/implementation/entrypoints/cgp_computer.md and
//! cgp-knowledge-base/cgp/reference/macros/cgp_producer.md.

use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::handler::{Computer, Handler, Producer, TryComputer};
use cgp::prelude::*;
use cgp_macro_test_util::snapshot_cgp_producer;
use futures::executor::block_on;

snapshot_cgp_producer! {
    #[cgp_producer(TheAnswer)]
    fn magic_number() -> u64 {
        42
    }

    expand_named_producer(output) {
        insta::assert_snapshot!(output, @"
        fn magic_number() -> u64 {
            42
        }
        impl<__Context__, __Code__> Producer<__Context__, __Code__> for TheAnswer {
            type Output = u64;
            fn produce(
                _context: &__Context__,
                _code: ::core::marker::PhantomData<__Code__>,
            ) -> Self::Output {
                magic_number()
            }
        }
        impl<__Context__, __Code__> IsProviderFor<ProducerComponent, __Context__, (__Code__)>
        for TheAnswer {}
        ///Provider `TheAnswer` for [`Producer`](cgp::macro_prelude::Producer).
        pub struct TheAnswer;
        impl DelegateComponent<ComputerComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<ComputerComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<Self>: IsProviderFor<ComputerComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<ComputerRefComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<ComputerRefComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<Self>: IsProviderFor<ComputerRefComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<TryComputerComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<TryComputerComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<Self>: IsProviderFor<TryComputerComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<TryComputerRefComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<TryComputerRefComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<
                Self,
            >: IsProviderFor<TryComputerRefComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<AsyncComputerComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<AsyncComputerComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<
                Self,
            >: IsProviderFor<AsyncComputerComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<AsyncComputerRefComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<AsyncComputerRefComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<
                Self,
            >: IsProviderFor<AsyncComputerRefComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<HandlerComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<HandlerComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<Self>: IsProviderFor<HandlerComponent, __Context__, __Params__>,
        {}
        impl DelegateComponent<HandlerRefComponent> for TheAnswer {
            type Delegate = PromoteProducer<Self>;
        }
        impl<
            __Context__,
            __Params__: ?Sized,
        > IsProviderFor<HandlerRefComponent, __Context__, __Params__> for TheAnswer
        where
            PromoteProducer<Self>: IsProviderFor<HandlerRefComponent, __Context__, __Params__>,
        {}
        ")
    }
}

#[cgp_producer]
fn nothing() {}

#[cgp_producer]
fn failing() -> Result<u64, String> {
    Err("nope".to_owned())
}

#[cgp_producer]
fn failing_as_value() -> core::result::Result<u64, String> {
    Err("nope".to_owned())
}

pub struct App;

delegate_components! {
    App {
        ErrorTypeProviderComponent:
            UseType<String>,
    }
}

#[test]
fn test_producer_output() {
    let code = PhantomData::<()>;

    assert_eq!(TheAnswer::produce(&App, code), 42);

    Nothing::produce(&App, code);

    assert_eq!(
        FailingAsValue::try_compute(&App, code, ()),
        Ok(Err("nope".to_owned())),
    );
}

// Property: for all functions with a return type written `Result<T, E>`, a fallible member of the
//   producer fails with the function's `Err`, and an infallible one gives the whole `Result`.
#[test]
fn test_fallible_producer() {
    let code = PhantomData::<()>;
    let error = || Err("nope".to_owned());

    assert_eq!(Failing::produce(&App, code), error());
    assert_eq!(Failing::compute(&App, code, ()), error());
    assert_eq!(Failing::try_compute(&App, code, ()), error());
    assert_eq!(block_on(Failing::handle(&App, code, ())), error());
}
