use core::marker::PhantomData;

/// The provider that implements a `#[derive_dyn]` component by reading a value of its
/// dyn-compatible trait from the context's field `Tag` and calling that value's methods, so the
/// context chooses the provider at runtime.
///
/// See [`UseDyn`](https://contextgeneric.dev/docs/reference/providers/use_dyn).
pub struct UseDyn<Tag>(pub PhantomData<Tag>);
