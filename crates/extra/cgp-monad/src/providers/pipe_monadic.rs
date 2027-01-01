use cgp::field::traits::{MapFields, MapType};
use cgp::field::types::{Cons, Nil};
use cgp::prelude::*;
use cgp_handler::{
    AsyncComputerComponent, ComposeHandlers, ComputerComponent, HandlerComponent,
    TryComputerComponent, TryPromote,
};

use crate::monadic::and_then::AndThenMonadic;
use crate::traits::{MonadicBind, MonadicTrans};

/// The provider that composes a `Product!` list of handlers under a monad marker, so each step
/// runs only on the previous step's continue case.
///
/// See [`PipeMonadic`](https://contextgeneric.dev/docs/reference/providers/monad/pipe_monadic).
pub struct PipeMonadic<M, Providers>(pub PhantomData<(M, Providers)>);

delegate_components! {
    <Provider, M, Providers: BindProviders<M, Provider = Provider>>
    PipeMonadic<M, Providers> {
        [
            ComputerComponent,
            AsyncComputerComponent,
        ]: Provider,
    }
}

// Support monadic piping of TryComputer by first demoting them to Computer,
// together with a monad transformer application of AndThenMonadic to the base monad,
// compose them, and then TryPromote them again back into TryComputer.

delegate_components! {
    <
        Provider,
        M1: MonadicTrans<AndThenMonadic, Stacked = M2>,
        M2,
        ProvidersA: MapFields<TryPromoteProviders, Mapped = ProvidersB>,
        ProvidersB: BindProviders<M2, Provider = Provider>,
    >
    PipeMonadic<M1, ProvidersA> {
        TryComputerComponent: TryPromote<Provider>,
        HandlerComponent: TryPromote<Provider>,
    }
}

/// Maps each provider to a [`TryPromote`] wrapper.
///
/// See [`PipeMonadic`](https://contextgeneric.dev/docs/reference/providers/monad/pipe_monadic).
pub struct TryPromoteProviders;

impl MapType for TryPromoteProviders {
    type Map<Provider> = TryPromote<Provider>;
}

trait BindProviders<M> {
    type Provider;
}

impl<M, ProviderA, ProviderB, RestProviders, OutProviders> BindProviders<M>
    for Cons<ProviderA, Cons<ProviderB, RestProviders>>
where
    Cons<ProviderB, RestProviders>: BindProviders<M, Provider = OutProviders>,
    M: MonadicBind<OutProviders>,
{
    type Provider = ComposeHandlers<ProviderA, M::Bound>;
}

impl<M, Provider> BindProviders<M> for Cons<Provider, Nil> {
    type Provider = Provider;
}
