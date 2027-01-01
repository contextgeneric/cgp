use core::marker::PhantomData;

/// The cell of a type-level path, a list of segments that a delegation table may hold as one key.
///
/// See [`PathCons`](https://contextgeneric.dev/docs/reference/types/path_cons).
pub struct PathCons<Head: ?Sized, Tail: ?Sized>(pub PhantomData<Head>, pub PhantomData<Tail>);
