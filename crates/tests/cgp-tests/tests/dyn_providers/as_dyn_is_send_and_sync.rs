//! `AsDyn<Provider>` is `Send` and `Sync` whatever the provider, so a dyn value stays usable from
//! other threads and from `Send` futures.
//!
//! See cgp-knowledge-base/cgp/reference/providers/as_dyn.md.

use core::marker::PhantomData;

use cgp::core::component::AsDyn;

/// A provider type that is neither `Send` nor `Sync`, because of its raw pointer.
pub struct NotSync(PhantomData<*const ()>);

fn require_send_sync<T: Send + Sync>() {}

// Concern: a wrapper that held `PhantomData<Provider>` would be `Sync` only for a `Sync` provider,
//   and a `Send` future that borrows the dyn value would then fail to compile.
// Handled: `AsDyn` holds `PhantomData<fn() -> Provider>`, which is `Send` and `Sync` for every
//   provider.
// Property: for all P, `AsDyn<P>: Send + Sync`.
#[test]
fn as_dyn_is_send_and_sync_for_a_provider_that_is_neither() {
    require_send_sync::<AsDyn<NotSync>>();
}
