//! Dispatch on an enum with a type parameter, called from a function that is itself generic over
//! that parameter.

use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(Bumper)]
#[derive_dispatch]
pub trait CanBump<T> {
    fn bump(&self, #[dispatch] value: &mut T);
}

#[derive(Debug, PartialEq, CgpData)]
pub enum Slot<A> {
    Filled(A),
    Spare(Spare),
}

#[derive(Debug, PartialEq)]
pub struct Counter(pub u32);
#[derive(Debug, PartialEq)]
pub struct Spare(pub String);

#[cgp_impl(new BumpCounter)]
impl Bumper<Counter> {
    fn bump(&self, value: &mut Counter) {
        value.0 += 1;
    }
}

#[cgp_impl(new BumpSpare)]
impl Bumper<Spare> {
    fn bump(&self, value: &mut Spare) {
        value.0.push('!');
    }
}

pub struct App;

delegate_components! {
    App {
        open BumperComponent;

        @BumperComponent.Counter: BumpCounter,
        @BumperComponent.Spare: BumpSpare,
        @BumperComponent.<A> Slot<A>: UseDispatch,
    }
}

check_components! {
    App {
        BumperComponent: Slot<Counter>,
    }
}

/// Bumps any slot whose filled payload `App` can bump.
pub fn bump_slot<A>(slot: &mut Slot<A>)
where
    App: CanBump<Slot<A>>,
{
    App.bump(slot)
}

// Property: for all `A` whose payload `App` can bump and all variants `V(p)` of `Slot<A>`,
//   `bump_slot(&mut Slot::V(p))` changes `p` as `App.bump(&mut p)` does.
// Relies on: `#[derive(CgpData)]`'s extractors, which yield each variant's payload and rule it
//   out of the remainder.
// Reaches: `bump_slot` names only `App: CanBump<Slot<A>>`, so the walk's bounds over
//   `Slot<A>`'s variant list are solved at the call with `A = Counter`, for both variants.
#[test]
fn dispatch_on_a_generic_enum_from_a_generic_caller() {
    let mut filled = Slot::Filled(Counter(1));
    bump_slot(&mut filled);
    assert_eq!(filled, Slot::Filled(Counter(2)));

    let mut spare: Slot<Counter> = Slot::Spare(Spare("s".to_owned()));
    bump_slot(&mut spare);
    assert_eq!(spare, Slot::Spare(Spare("s!".to_owned())));
}
