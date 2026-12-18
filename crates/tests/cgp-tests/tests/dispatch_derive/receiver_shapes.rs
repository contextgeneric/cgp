//! Dispatch on the receiver for traits of the shapes the walk must carry: an imported abstract
//! type that every payload must share with the enum, an associated type, several methods, a
//! method type parameter, an imported type in a method type parameter's bound, and an `async`
//! method.

use core::fmt::Display;

use cgp::core::component::UseDispatch;
use cgp::core::error::{ErrorRaiserComponent, ErrorTypeProviderComponent};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

#[cgp_component(Validator)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanValidate {
    fn validate(#[dispatch] &self) -> Result<(), Error>;
}

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize {
    type Summary: Display;

    fn summarize(#[dispatch] &self) -> Self::Summary;

    fn render<W: core::fmt::Write>(#[dispatch] &self, out: &mut W);
}

#[cgp_component(Converter)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanConvert {
    fn convert<E: From<Error>>(#[dispatch] &self) -> Result<u32, E>;
}

#[async_trait]
#[cgp_component(Pricer)]
#[derive_dispatch]
pub trait CanPrice {
    async fn price(#[dispatch] &self) -> u32;
}

#[derive(Debug)]
pub struct Even(pub u32);
#[derive(Debug)]
pub struct Short(pub String);

#[cgp_impl(new ValidateEven)]
#[uses(CanRaiseError<String>)]
#[use_type(HasErrorType.Error)]
impl Validator for Even {
    fn validate(&self) -> Result<(), Error> {
        if self.0 % 2 == 0 {
            Ok(())
        } else {
            Err(Self::raise_error(format!("{} is odd", self.0)))
        }
    }
}

impl CanValidate for Short {
    fn validate(&self) -> Result<(), String> {
        if self.0.len() < 4 {
            Ok(())
        } else {
            Err(format!("{} is long", self.0))
        }
    }
}

impl CanSummarize for Even {
    type Summary = String;

    fn summarize(&self) -> String {
        format!("even {}", self.0)
    }

    fn render<W: core::fmt::Write>(&self, out: &mut W) {
        write!(out, "<{}>", self.0).unwrap();
    }
}

impl CanSummarize for Short {
    type Summary = String;

    fn summarize(&self) -> String {
        format!("short {}", self.0)
    }

    fn render<W: core::fmt::Write>(&self, out: &mut W) {
        write!(out, "[{}]", self.0).unwrap();
    }
}

impl CanPrice for Even {
    async fn price(&self) -> u32 {
        self.0 * 10
    }
}

impl CanPrice for Short {
    async fn price(&self) -> u32 {
        self.0.len() as u32
    }
}

impl CanConvert for Even {
    fn convert<E: From<String>>(&self) -> Result<u32, E> {
        Ok(self.0)
    }
}

impl CanConvert for Short {
    fn convert<E: From<String>>(&self) -> Result<u32, E> {
        Err(E::from(self.0.clone()))
    }
}

delegate_components! {
    Even {
        ErrorTypeProviderComponent: UseType<String>,
        ErrorRaiserComponent: RaiseFrom,
        ValidatorComponent: ValidateEven,
    }
}

delegate_components! {
    Short {
        ErrorTypeProviderComponent: UseType<String>,
    }
}

#[derive(Debug, CgpData)]
pub enum Input {
    Even(Even),
    Short(Short),
}

delegate_components! {
    Input {
        ErrorTypeProviderComponent: UseType<String>,
        [ValidatorComponent, SummarizerComponent, ConverterComponent, PricerComponent]: UseDispatch,
    }
}

check_components! {
    Input {
        ValidatorComponent,
        SummarizerComponent,
        ConverterComponent,
        PricerComponent,
    }
}

// Property: for all variants `V(p)` of `Input`, `Input::V(p).validate()` equals `p.validate()`,
//   whose error is the payload's `Error`, which the walk requires to equal `Input`'s.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `Even` returns `Ok` and an error raised through its own wiring, and `Short` an error
//   from its direct impl, so both payloads' errors pass through `Input`'s `Error`.
#[test]
fn dispatch_on_the_receiver_returns_the_shared_error_type() {
    assert_eq!(Input::Even(Even(4)).validate(), Even(4).validate());
    assert_eq!(Input::Even(Even(3)).validate(), Err("3 is odd".to_owned()));
    assert_eq!(
        Input::Short(Short("hello".into())).validate(),
        Short("hello".into()).validate()
    );
}

// Property: for all variants `V(p)` of `Input`, `Input::V(p).summarize()` equals
//   `p.summarize()`, and `render` writes what `p.render` writes, for a method type parameter `W`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: each value holds a different variant, whose payloads give the same `Summary` type and
//   write different text.
#[test]
fn dispatch_on_the_receiver_agrees_on_the_associated_type() {
    let summary: String = Input::Short(Short("ab".into())).summarize();
    assert_eq!(summary, Short("ab".into()).summarize());
    assert_eq!(Input::Even(Even(2)).summarize(), "even 2");

    let mut out = String::new();
    Input::Even(Even(2)).render(&mut out);
    Input::Short(Short("ab".into())).render(&mut out);
    assert_eq!(out, "<2>[ab]");
}

// Property: for all variants `V(p)` of `Input`, awaiting `Input::V(p).price()` gives what
//   awaiting `p.price()` gives.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method is rewritten by `#[async_trait]` before `#[derive_dispatch]` sees it, so
//   the walk returns a future; each value holds a different variant.
#[test]
fn dispatch_on_the_receiver_awaits_an_async_method() {
    let price = |input: Input| futures::executor::block_on(input.price());

    assert_eq!(price(Input::Even(Even(3))), 30);
    assert_eq!(price(Input::Short(Short("abcd".into()))), 4);
}

fn assert_send<T: Send>(value: T) -> T {
    value
}

// Concern: an async method's walk over a borrowed receiver could take the borrow's lifetime as a
//   parameter of the walk trait, under which rustc cannot prove the future `Send`.
// Handled: the walk takes no lifetime parameter, since the method's signature names the borrow
//   only in the receiver.
// Property: for a local `Input`, the future of `price` is `Send`, and awaiting it gives the
//   payload's result.
// Reaches: the value is local, so its borrow is shorter than `'static`.
#[test]
fn dispatch_on_a_borrowed_receiver_gives_a_send_future() {
    let input = Input::Short(Short("abc".into()));
    let price = assert_send(input.price());
    assert_eq!(futures::executor::block_on(price), 3);
}

#[derive(Debug, PartialEq)]
pub struct Wrapped(pub String);

impl From<String> for Wrapped {
    fn from(message: String) -> Self {
        Wrapped(message)
    }
}

// Property: for all variants `V(p)` of `Input` and all `E: From<Error>`,
//   `Input::V(p).convert::<E>()` equals `p.convert::<E>()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method type parameter's bound names the imported `Error`, which the walk's bound
//   must read as the shared `__Error__`; `Short` converts its error into `Wrapped` and `Even`
//   succeeds.
#[test]
fn dispatch_on_the_receiver_carries_an_imported_type_in_a_method_bound() {
    assert_eq!(
        Input::Short(Short("ab".into())).convert::<Wrapped>(),
        Short("ab".into()).convert::<Wrapped>()
    );
    assert_eq!(Input::Even(Even(2)).convert::<Wrapped>(), Ok(2));
}
