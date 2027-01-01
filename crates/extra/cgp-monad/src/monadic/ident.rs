use crate::traits::{MonadLayer, MonadicBind, MonadicTrans};

/// The identity monad: it threads every value forward and never short-circuits.
///
/// See
/// [`IdentMonadic`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct IdentMonadic;

impl<M> MonadicTrans<M> for IdentMonadic {
    type Stacked = M;
}

impl<Provider> MonadicBind<Provider> for IdentMonadic {
    type Bound = Provider;
}

impl<T> MonadLayer<T> for IdentMonadic {
    type Value = T;

    fn lift(value: T) -> T {
        value
    }
}
