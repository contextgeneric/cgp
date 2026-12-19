//! Dispatch in the walk lifetime cases that no other file of this target covers: a marked borrow
//! fixed at `'static` on the receiver and on an argument, a marked argument fixed at a trait
//! lifetime, a `&mut` receiver fixed at a trait lifetime, a `&mut` argument named by the
//! method, and async walks over a borrow that keep their `'__a__` because the output names it.
//! The knowledge base's `cgp/implementation/asts/attributes/derive_dispatch.md` states the
//! rules each case follows.

use cgp::core::component::UseDispatch;
use cgp::core::field::types::Life;
use cgp::prelude::*;
use futures::executor::block_on;

#[cgp_component(Tagger)]
#[derive_dispatch]
pub trait CanTag {
    fn tag(#[dispatch] &'static self) -> &'static str;
}

#[cgp_component(Grower)]
#[derive_dispatch]
pub trait CanGrow<'a> {
    fn grow(#[dispatch] &'a mut self) -> &'a mut u32;
}

#[allow(async_fn_in_trait)]
#[cgp_component(AsyncNamer)]
#[derive_dispatch]
pub trait CanNameAsync {
    async fn name(#[dispatch] &self) -> &str;
}

#[derive(Debug, CgpData)]
pub enum Counter {
    Small(Small),
    Large(Large),
}

#[derive(Debug)]
pub struct Small(pub u32);
#[derive(Debug)]
pub struct Large(pub u32);

impl CanTag for Small {
    fn tag(&'static self) -> &'static str {
        "small"
    }
}

impl CanTag for Large {
    fn tag(&'static self) -> &'static str {
        "large"
    }
}

impl<'a> CanGrow<'a> for Small {
    fn grow(&'a mut self) -> &'a mut u32 {
        &mut self.0
    }
}

impl<'a> CanGrow<'a> for Large {
    fn grow(&'a mut self) -> &'a mut u32 {
        self.0 += 100;
        &mut self.0
    }
}

impl CanNameAsync for Small {
    async fn name(&self) -> &str {
        "small"
    }
}

impl CanNameAsync for Large {
    async fn name(&self) -> &str {
        "large"
    }
}

delegate_components! {
    Counter {
        [
            TaggerComponent,
            GrowerComponent,
            AsyncNamerComponent,
        ]: UseDispatch,
    }
}

check_components! {
    Counter {
        TaggerComponent,
        GrowerComponent: Life<'static>,
        AsyncNamerComponent,
    }
}

#[cgp_component(Peeker)]
#[derive_dispatch]
pub trait CanPeek<'a, T> {
    fn peek(&self, #[dispatch] value: &'a T) -> &'a str;
}

#[cgp_component(StaticPeeker)]
#[derive_dispatch]
pub trait CanPeekStatic<T> {
    fn peek_static(&self, #[dispatch] value: &'static T) -> &'static str;
}

#[cgp_component(Taker)]
#[derive_dispatch]
pub trait CanTake<T> {
    fn take<'a>(&self, #[dispatch] value: &'a mut T) -> &'a str;
}

#[allow(async_fn_in_trait)]
#[cgp_component(AsyncPicker)]
#[derive_dispatch]
pub trait CanPickAsync<T> {
    async fn pick<'a>(&self, #[dispatch] value: &'a T, other: &'a str) -> &'a str;
}

#[derive(Debug, CgpData)]
pub enum Item<'x> {
    Word(Word<'x>),
    Count(Count),
}

#[derive(Debug)]
pub struct Word<'x>(pub &'x str);
#[derive(Debug)]
pub struct Count(pub u32);

#[cgp_impl(new PeekWord)]
impl<'a, 'x> Peeker<'a, Word<'x>> {
    fn peek(&self, value: &'a Word<'x>) -> &'a str {
        value.0
    }
}

#[cgp_impl(new PeekCount)]
impl<'a> Peeker<'a, Count> {
    fn peek(&self, _value: &'a Count) -> &'a str {
        "count"
    }
}

#[cgp_impl(new PeekWordStatic)]
impl<'x> StaticPeeker<Word<'x>> {
    fn peek_static(&self, value: &'static Word<'x>) -> &'static str {
        if value.0.is_empty() { "empty" } else { "word" }
    }
}

#[cgp_impl(new PeekCountStatic)]
impl StaticPeeker<Count> {
    fn peek_static(&self, _value: &'static Count) -> &'static str {
        "count"
    }
}

#[cgp_impl(new TakeWord)]
impl<'x> Taker<Word<'x>> {
    fn take<'a>(&self, value: &'a mut Word<'x>) -> &'a str {
        value.0
    }
}

#[cgp_impl(new TakeCount)]
impl Taker<Count> {
    fn take<'a>(&self, value: &'a mut Count) -> &'a str {
        value.0 += 1;
        "count"
    }
}

#[cgp_impl(new PickWord)]
impl<'x> AsyncPicker<Word<'x>> {
    async fn pick<'a>(&self, value: &'a Word<'x>, _other: &'a str) -> &'a str {
        value.0
    }
}

#[cgp_impl(new PickCount)]
impl AsyncPicker<Count> {
    async fn pick<'a>(&self, _value: &'a Count, other: &'a str) -> &'a str {
        other
    }
}

pub struct App;

delegate_components! {
    App {
        open {
            PeekerComponent,
            StaticPeekerComponent,
            TakerComponent,
            AsyncPickerComponent,
        };

        @PeekerComponent.<'x> Word<'x>: PeekWord,
        @PeekerComponent.Count: PeekCount,
        @PeekerComponent.<'x> Item<'x>: UseDispatch,
        @StaticPeekerComponent.<'x> Word<'x>: PeekWordStatic,
        @StaticPeekerComponent.Count: PeekCountStatic,
        @StaticPeekerComponent.<'x> Item<'x>: UseDispatch,
        @TakerComponent.<'x> Word<'x>: TakeWord,
        @TakerComponent.Count: TakeCount,
        @TakerComponent.<'x> Item<'x>: UseDispatch,
        @AsyncPickerComponent.<'x> Word<'x>: PickWord,
        @AsyncPickerComponent.Count: PickCount,
        @AsyncPickerComponent.<'x> Item<'x>: UseDispatch,
    }
}

check_components! {
    App {
        PeekerComponent: (Life<'static>, Item<'static>),
        StaticPeekerComponent: Item<'static>,
        TakerComponent: Item<'static>,
        AsyncPickerComponent: Item<'static>,
    }
}

// Property: for all variants `V(p)` of `Counter` borrowed for `'static`, `Counter::V(p).tag()`
//   equals `p.tag()`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `&'static self` names a lifetime the method does not declare, so the walk keeps
//   `'static` as its fixed lifetime instead of quantifying `'__a__`.
#[test]
fn dispatch_on_a_receiver_fixed_at_static() {
    let small: &'static Counter = Box::leak(Box::new(Counter::Small(Small(1))));
    let large: &'static Counter = Box::leak(Box::new(Counter::Large(Large(1))));

    assert_eq!(small.tag(), Box::leak(Box::new(Small(1))).tag());
    assert_eq!(large.tag(), "large");
}

// Property: for all variants `V(p)` of `Counter`, `Counter::V(p).grow()` returns a borrow of the
//   field that `p.grow()` returns, with `p.grow()`'s effects, and a write through it changes the
//   payload.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `&'a mut self` names the trait's `'a`, so the walk is fixed at `'a` under the `&mut`
//   form, whose extractor is `ExtractorMut<'a>`.
#[test]
fn dispatch_on_a_mut_receiver_fixed_at_a_trait_lifetime() {
    let mut small = Counter::Small(Small(1));
    *small.grow() += 1;
    assert!(
        matches!(small, Counter::Small(Small(2))),
        "the write reaches the small payload: {small:?}"
    );

    let mut large = Counter::Large(Large(1));
    *large.grow() += 1;
    assert!(
        matches!(large, Counter::Large(Large(102))),
        "the large payload's own effect and the write both reach it: {large:?}"
    );
}

// Property: for all variants `V(p)` of `Counter`, awaiting `Counter::V(p).name()` gives what
//   awaiting `p.name()` gives.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the elided output of an async method under `&self` becomes `'__a__`, so the signature
//   names `'__a__` outside the marked input and the walk keeps it as a parameter, the async case
//   that is not lifetime-free.
#[test]
fn dispatch_awaits_an_async_receiver_whose_output_borrows_it() {
    let small = Counter::Small(Small(1));
    assert_eq!(block_on(small.name()), block_on(Small(1).name()));
    assert_eq!(block_on(Counter::Large(Large(1)).name()), "large");
}

// Property: for all variants `V(p)` of `Item`, `App.peek(&Item::V(p))` equals `App.peek(&p)`, and
//   the borrow it returns lives for the trait's `'a`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the marked argument `&'a T` names the trait's `'a`, so the walk is fixed at `'a`, and
//   the word borrows a local `String`, so the enum's lifetime is shorter than `'static`.
#[test]
fn dispatch_on_an_argument_fixed_at_a_trait_lifetime() {
    let text = String::from("local");
    let word = Item::Word(Word(&text));

    assert_eq!(App.peek(&word), App.peek(&Word(&text)));
    assert_eq!(App.peek(&Item::Count(Count(1))), "count");
}

// Property: for all variants `V(p)` of `Item` borrowed for `'static`, `App.peek_static(v)` equals
//   `App.peek_static(&p)`.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the marked argument `&'static T` names a lifetime the method does not declare, so the
//   walk keeps `'static` under argument dispatch.
#[test]
fn dispatch_on_an_argument_fixed_at_static() {
    let word: &'static Item<'static> = Box::leak(Box::new(Item::Word(Word(""))));
    let count: &'static Item<'static> = Box::leak(Box::new(Item::Count(Count(1))));

    assert_eq!(
        App.peek_static(word),
        App.peek_static(Box::leak(Box::new(Word(""))))
    );
    assert_eq!(App.peek_static(count), "count");
}

// Property: for all variants `V(p)` of `Item`, `App.take(&mut Item::V(p))` returns what
//   `App.take(&mut p)` returns, with its effects on the payload.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the marked `&'a mut T` names the method's own `'a`, so the walk replaces it with
//   `'__a__` under the `&mut` form; the word is the first variant and the count the last, after
//   the word's miss, and only the count's provider changes its payload.
#[test]
fn dispatch_on_a_mut_argument_with_a_method_lifetime() {
    let mut word = Item::Word(Word("word"));
    assert_eq!(App.take(&mut word), App.take(&mut Word("word")));

    let mut count = Item::Count(Count(5));
    assert_eq!(App.take(&mut count), "count");
    assert!(
        matches!(count, Item::Count(Count(6))),
        "the count's provider changes its payload: {count:?}"
    );
}

// Property: for all variants `V(p)` of `Item` and all `o`, awaiting `App.pick(&Item::V(p), o)`
//   gives what awaiting `App.pick(&p, o)` gives.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: the method's `'a` becomes `'__a__`, which `other` and the output also name, so the
//   async walk keeps its lifetime parameter under argument dispatch; `Word` returns the payload's
//   borrow and `Count` the other argument. The word borrows a `'static` string, because the walk's
//   `for<'__a__>` bound holds only for an enum that outlives every lifetime, as the knowledge
//   base's Known issues state.
#[test]
fn dispatch_awaits_an_async_argument_whose_lifetime_the_output_names() {
    let other = String::from("other");
    let word = Item::Word(Word("word"));

    assert_eq!(
        block_on(App.pick(&word, &other)),
        block_on(App.pick(&Word("word"), &other))
    );
    assert_eq!(block_on(App.pick(&Item::Count(Count(1)), &other)), "other");
}
