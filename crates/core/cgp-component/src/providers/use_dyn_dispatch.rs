/// The provider that implements a `#[derive_dyn_dispatch]` component for a pointer to a trait
/// object, such as `Box<dyn DynDispatchEncoder<Context>>`, by calling the provider that the
/// context wires for the type of the value behind it.
///
/// Property: for all values `v: V` that a context accepts, and all pointers `p` to `v` as a trait
/// object, a method called with `p` in the marked position returns what it returns for `v`, with
/// the same context and other arguments.
///
/// See [`UseDynDispatch`](https://contextgeneric.dev/docs/reference/providers/use_dyn_dispatch).
pub struct UseDynDispatch;
