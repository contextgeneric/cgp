use cgp::prelude::*;
use cgp_handler::{AsyncComputer, AsyncComputerComponent, Computer, ComputerComponent};

use crate::monadic::ident::IdentMonadic;
use crate::traits::{ContainsValue, LiftValue, MonadicBind, MonadicTrans};

/// The monad that continues on a step's Err value and stops on the first Ok, as
/// `Result::or_else` does, for a fallback chain. PipeMonadic folds a pipeline under it with
/// OrElse.
///
/// See
/// [`OrElseMonadic`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct OrElseMonadic;

/// The `or_else` monad as a transformer over a base monad `M`, so monads stack over nested
/// results.
///
/// See
/// [`OrElseMonadicTrans`](https://contextgeneric.dev/docs/reference/providers/monad#the-monad-markers).
pub struct OrElseMonadicTrans<M>(pub PhantomData<M>);

/// The per-step provider of the `or_else` monad: run the continuation on a step's Err value and
/// stop on Ok. PipeMonadic composes it under OrElseMonadic.
///
/// See [`OrElse`](https://contextgeneric.dev/docs/reference/providers/monad/or_else).
pub struct OrElse<M, Cont>(pub PhantomData<(M, Cont)>);

impl<M> MonadicTrans<M> for OrElseMonadic {
    type M = OrElseMonadicTrans<M>;
}

impl<M1, M2, M3> MonadicTrans<M2> for OrElseMonadicTrans<M1>
where
    M1: MonadicTrans<M2, M = M3>,
{
    type M = OrElseMonadicTrans<M3>;
}

impl<M, Provider> MonadicBind<Provider> for OrElseMonadicTrans<M>
where
    M: MonadicBind<OrElse<M, Provider>>,
{
    type Provider = M::Provider;
}

impl<Provider> MonadicBind<Provider> for OrElseMonadic {
    type Provider = OrElse<IdentMonadic, Provider>;
}

impl<T, E> ContainsValue<Result<T, E>> for OrElseMonadic {
    type Value = E;
}

impl<T, E> LiftValue<E, Result<T, E>> for OrElseMonadic {
    type Output = Result<T, E>;

    fn lift_value(value: E) -> Self::Output {
        Err(value)
    }

    fn lift_output(output: Result<T, E>) -> Self::Output {
        output
    }
}

impl<T, E, V, M> ContainsValue<V> for OrElseMonadicTrans<M>
where
    M: ContainsValue<V, Value = Result<T, E>>,
{
    type Value = E;
}

impl<T, E, V, M> LiftValue<E, V> for OrElseMonadicTrans<M>
where
    M: ContainsValue<V, Value = Result<T, E>> + LiftValue<Result<T, E>, V>,
{
    type Output = M::Output;

    fn lift_value(value: E) -> Self::Output {
        M::lift_value(Err(value))
    }

    fn lift_output(output: V) -> Self::Output {
        M::lift_output(output)
    }
}

#[cgp_provider]
impl<Context, Code, T, E1, E2, M, Cont> Computer<Context, Code, Result<T, E1>> for OrElse<M, Cont>
where
    Cont: Computer<Context, Code, E1>,
    M: ContainsValue<Cont::Output, Value = Result<T, E2>> + LiftValue<Result<T, E2>, Cont::Output>,
{
    type Output = M::Output;

    fn compute(context: &Context, code: PhantomData<Code>, input: Result<T, E1>) -> Self::Output {
        match input {
            Err(value) => M::lift_output(Cont::compute(context, code, value)),
            Ok(err) => M::lift_value(Ok(err)),
        }
    }
}

#[cgp_provider]
impl<Context, Code, T, E1, E2, M, Cont> AsyncComputer<Context, Code, Result<T, E1>>
    for OrElse<M, Cont>
where
    Cont: AsyncComputer<Context, Code, E1>,
    M: ContainsValue<Cont::Output, Value = Result<T, E2>> + LiftValue<Result<T, E2>, Cont::Output>,
{
    type Output = M::Output;

    async fn compute_async(
        context: &Context,
        code: PhantomData<Code>,
        input: Result<T, E1>,
    ) -> Self::Output {
        match input {
            Err(value) => M::lift_output(Cont::compute_async(context, code, value).await),
            Ok(err) => M::lift_value(Ok(err)),
        }
    }
}
