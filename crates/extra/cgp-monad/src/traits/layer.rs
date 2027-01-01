/// The monad trait of one layer over a step's output: the value that goes on to the next step, and
/// the way back from such a value to a whole output.
///
/// The value is the `Ok` payload under `AndThenMonadic`, the error under `OrElseMonadic`, and the
/// whole output under `IdentMonadic`.
///
/// See [`MonadLayer`](https://contextgeneric.dev/docs/reference/traits/monad/monad_layer).
pub trait MonadLayer<Output> {
    /// The value that goes on.
    type Value;

    /// Makes an output from a value, as a step does that stops the pipeline.
    fn lift(value: Self::Value) -> Output;
}
