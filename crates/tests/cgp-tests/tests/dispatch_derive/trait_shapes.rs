//! Dispatch on traits of the shapes the walk must carry: an associated type that every variant
//! agrees on, several methods, a method type parameter, a copied bound on the dispatched type, a
//! later dispatched type parameter, and `async` methods with and without `#[async_trait]`, one
//! of them on a marked `&mut` argument.

use core::fmt::{Debug, Write};

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[derive(Debug, CgpData)]
pub enum Item {
    Book(Book),
    Pen(Pen),
}

#[derive(Debug)]
pub struct Book(pub u32);
#[derive(Debug)]
pub struct Pen(pub u32);

#[cgp_component(Summarizer)]
#[derive_dispatch]
pub trait CanSummarize<Code, T: Debug> {
    type Summary: Debug;

    fn summarize(&self, #[dispatch] value: &T) -> Self::Summary;

    fn weight(&self, scale: u32, #[dispatch] value: &T) -> u32;

    fn write_to<W: Write>(&self, #[dispatch] value: &T, out: &mut W);
}

#[async_trait]
#[cgp_component(AsyncPricer)]
#[derive_dispatch]
pub trait CanPriceAsync<T> {
    async fn price(&self, #[dispatch] value: &T) -> u32;
}

// A plain `async fn`, which the provider trait keeps as `async fn`, unlike `#[async_trait]`.
#[allow(async_fn_in_trait)]
#[cgp_component(AsyncCounter)]
#[derive_dispatch]
pub trait CanCountAsync<T> {
    async fn count(&self, #[dispatch] value: &T) -> u32;
}

#[async_trait]
#[cgp_component(AsyncRestocker)]
#[derive_dispatch]
pub trait CanRestockAsync<T> {
    async fn restock(&self, #[dispatch] value: &mut T) -> u32;
}

pub struct Retail;

#[cgp_impl(new SummarizeBook)]
impl<Code> Summarizer<Code, Book> {
    type Summary = String;

    fn summarize(&self, value: &Book) -> String {
        format!("book of {} pages", value.0)
    }

    fn weight(&self, scale: u32, value: &Book) -> u32 {
        value.0 * scale
    }

    fn write_to<W: Write>(&self, value: &Book, out: &mut W) {
        write!(out, "[{value:?}]").unwrap();
    }
}

#[cgp_impl(new SummarizePen)]
impl<Code> Summarizer<Code, Pen> {
    type Summary = String;

    fn summarize(&self, value: &Pen) -> String {
        format!("pen of {} colors", value.0)
    }

    fn weight(&self, scale: u32, value: &Pen) -> u32 {
        value.0 + scale
    }

    fn write_to<W: Write>(&self, value: &Pen, out: &mut W) {
        write!(out, "<{value:?}>").unwrap();
    }
}

#[cgp_impl(new PriceBook)]
impl AsyncPricer<Book> {
    async fn price(&self, value: &Book) -> u32 {
        value.0 * 10
    }
}

#[cgp_impl(new PricePen)]
impl AsyncPricer<Pen> {
    async fn price(&self, value: &Pen) -> u32 {
        value.0 + 1
    }
}

#[cgp_impl(new CountBook)]
impl AsyncCounter<Book> {
    async fn count(&self, value: &Book) -> u32 {
        value.0
    }
}

#[cgp_impl(new CountPen)]
impl AsyncCounter<Pen> {
    async fn count(&self, _value: &Pen) -> u32 {
        1
    }
}

#[cgp_impl(new RestockBook)]
impl AsyncRestocker<Book> {
    async fn restock(&self, value: &mut Book) -> u32 {
        value.0 += 1;
        value.0
    }
}

#[cgp_impl(new RestockPen)]
impl AsyncRestocker<Pen> {
    async fn restock(&self, value: &mut Pen) -> u32 {
        value.0 += 10;
        value.0
    }
}

pub struct App;

delegate_components! {
    App {
        open {
            SummarizerComponent,
            AsyncPricerComponent,
            AsyncCounterComponent,
            AsyncRestockerComponent,
        };

        @SummarizerComponent.<Code> Code.Book: SummarizeBook,
        @SummarizerComponent.<Code> Code.Pen: SummarizePen,
        @SummarizerComponent.Retail.Item: UseDispatch,
        @AsyncPricerComponent.Book: PriceBook,
        @AsyncPricerComponent.Pen: PricePen,
        @AsyncPricerComponent.Item: UseDispatch,
        @AsyncCounterComponent.Book: CountBook,
        @AsyncCounterComponent.Pen: CountPen,
        @AsyncCounterComponent.Item: UseDispatch,
        @AsyncRestockerComponent.Book: RestockBook,
        @AsyncRestockerComponent.Pen: RestockPen,
        @AsyncRestockerComponent.Item: UseDispatch,
    }
}

check_components! {
    App {
        SummarizerComponent: (Retail, Item),
        AsyncPricerComponent: Item,
        AsyncCounterComponent: Item,
        AsyncRestockerComponent: Item,
    }
}

fn block_on<F: core::future::Future>(future: F) -> F::Output {
    futures::executor::block_on(future)
}

// Property: for all variants `V(p)`, each method of `CanSummarize<Retail, Item>` returns what the
//   same method returns for `p`, and the dispatched `Summary` is the variants' agreed type.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `T`, the dispatched parameter, is the trait's second type parameter, so the walk must
//   carry `Code` through unchanged; `write_to` has its own type parameter `W`, and `T: Debug` is
//   a bound the walk copies to each payload.
#[test]
fn dispatch_carries_associated_types_generics_and_bounds() {
    let summary: String =
        <App as CanSummarize<Retail, Item>>::summarize(&App, &Item::Book(Book(3)));
    assert_eq!(
        summary,
        <App as CanSummarize<Retail, Book>>::summarize(&App, &Book(3))
    );

    assert_eq!(
        <App as CanSummarize<Retail, Item>>::weight(&App, 2, &Item::Pen(Pen(5))),
        7
    );
    assert_eq!(
        <App as CanSummarize<Retail, Item>>::weight(&App, 2, &Item::Book(Book(5))),
        10
    );

    let mut out = String::new();
    <App as CanSummarize<Retail, Item>>::write_to(&App, &Item::Book(Book(1)), &mut out);
    <App as CanSummarize<Retail, Item>>::write_to(&App, &Item::Pen(Pen(2)), &mut out);
    assert_eq!(out, "[Book(1)]<Pen(2)>");
}

// Property: for all variants `V(p)`, awaiting `App.price(&Item::V(p))` gives what awaiting
//   `App.price(&p)` gives.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `#[async_trait]` above `#[cgp_component]` rewrote the method to return
//   `impl Future`, so the walk returns a future and the provider awaits each payload's call.
#[test]
fn dispatch_awaits_an_async_method() {
    assert_eq!(
        block_on(App.price(&Item::Book(Book(4)))),
        block_on(App.price(&Book(4)))
    );
    assert_eq!(block_on(App.price(&Item::Pen(Pen(4)))), 5);
}

// Property: for all variants `V(p)`, awaiting `App.count(&Item::V(p))` gives what awaiting
//   `App.count(&p)` gives, for a method the provider trait keeps as `async fn`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: without `#[async_trait]`, the provider trait's method is still `async`, so the
//   `UseDispatch` impl is an `async fn` that awaits the walk's future.
#[test]
fn dispatch_awaits_a_plain_async_fn() {
    assert_eq!(
        block_on(App.count(&Item::Book(Book(9)))),
        block_on(App.count(&Book(9)))
    );
    assert_eq!(block_on(App.count(&Item::Pen(Pen(9)))), 1);
}

fn assert_send<T: Send>(value: T) -> T {
    value
}

// Concern: an async method's walk over a borrowed argument could take the borrow's lifetime as a
//   parameter of the walk trait. rustc cannot then prove the dispatched future `Send` (rust-lang
//   issue 100013).
// Handled: the walk of an async method takes no lifetime parameter when its signature names the
//   borrow only in the marked argument, and reads the payload through `Borrow` or `BorrowMut`.
// Property: for the concrete `App` and a local `Item`, the futures of `price`, `count`, and
//   `restock` are `Send`, and awaiting them gives the payload's result.
// Reaches: each input is a local value, so its borrow is shorter than `'static`; `restock`
//   marks a `&mut` argument, whose payload the walk reads through `BorrowMut`.
#[test]
fn dispatched_async_futures_over_a_borrowed_argument_are_send() {
    let item = Item::Pen(Pen(4));
    assert_eq!(
        block_on(assert_send(App.price(&item))),
        block_on(App.price(&Pen(4)))
    );

    let item = Item::Book(Book(9));
    assert_eq!(
        block_on(assert_send(App.count(&item))),
        block_on(App.count(&Book(9)))
    );

    let mut item = Item::Book(Book(2));
    assert_eq!(block_on(assert_send(App.restock(&mut item))), 3);
    assert!(
        matches!(item, Item::Book(Book(3))),
        "restock updates the payload in place"
    );

    let mut item = Item::Pen(Pen(2));
    assert_eq!(block_on(assert_send(App.restock(&mut item))), 12);
}
