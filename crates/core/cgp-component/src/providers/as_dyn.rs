use core::marker::PhantomData;

/// The value form of a provider: a `#[derive_dyn]` component's dyn-compatible trait is
/// implemented for `AsDyn<Provider>` whenever `Provider` implements the component's provider
/// trait, so a context can hold the provider as a trait object and choose it at runtime.
///
/// It holds `PhantomData<fn() -> Provider>`, so it is `Send` and `Sync` whatever the provider.
///
/// See [`AsDyn`](https://contextgeneric.dev/docs/reference/providers/as_dyn).
pub struct AsDyn<Provider>(pub PhantomData<fn() -> Provider>);

impl<Provider> AsDyn<Provider> {
    /// Returns the value form of `Provider`.
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

impl<Provider> Default for AsDyn<Provider> {
    fn default() -> Self {
        Self::new()
    }
}
