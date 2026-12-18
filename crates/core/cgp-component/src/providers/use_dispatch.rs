use core::marker::PhantomData;

use crate::UseContext;

/// The provider that implements a `#[derive_dispatch]` component by matching the value its
/// methods mark with `#[dispatch]` on its enum variant, and calling `Inner` with the variant's
/// payload.
///
/// Property: for all enums `E` with a variant `V(P)` and all `p: P`, a method called with
/// `E::V(p)` in the marked position returns what `Inner`'s method returns for `p`, with the same
/// context and other arguments.
///
/// See [`UseDispatch`](https://contextgeneric.dev/docs/reference/providers/use_dispatch).
pub struct UseDispatch<Inner = UseContext>(pub PhantomData<Inner>);
