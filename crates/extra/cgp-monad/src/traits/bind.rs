/// The monad trait that turns a continuation provider into the bind step running it, `AndThen` for
/// `AndThenMonadic` and `OrElse` for `OrElseMonadic`.
///
/// See [`MonadicBind`](https://contextgeneric.dev/docs/reference/traits/monad/monadic_bind).
pub trait MonadicBind<Provider> {
    /// The step that runs the continuation.
    type Bound;
}
