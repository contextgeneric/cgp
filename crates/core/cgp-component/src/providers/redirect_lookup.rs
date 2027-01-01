use core::marker::PhantomData;

/// The provider that looks a component up at `Path` in the table `Components`, instead of at the
/// component's marker.
///
/// Namespaces and the `open` statement of `delegate_components!` route a component to it. See
/// [`RedirectLookup`](https://contextgeneric.dev/docs/reference/providers/redirect_lookup).
pub struct RedirectLookup<Components, Path>(pub PhantomData<(Components, Path)>);
