//! The bundles that serve the rest of the handler family from a provider of one member.
//!
//! Each entry names its steps from that provider on, and never another entry of the bundle. So the
//! provider has to implement the one member and nothing else, whether it is wired to the bundle
//! itself, as the function macros do, or is given to it by a context.

use cgp::prelude::*;

use crate::{
    AsyncComputerComponent, AsyncComputerRefComponent, ComputerComponent, ComputerRefComponent,
    HandlerComponent, HandlerRefComponent, Promote, PromoteAsync, PromoteRef, TryComputerComponent,
    TryComputerRefComponent, TryPromote,
};

delegate_components! {
    /// Serves the other seven computing components from a `Computer`, whose output the fallible
    /// ones return as a success.
    ///
    /// See
    /// [`PromoteComputer`](https://contextgeneric.dev/docs/reference/providers/handler/promote_computer).
    <Provider>
    new PromoteComputer<Provider> {
        ComputerRefComponent: PromoteRef<Provider>,
        TryComputerComponent: Promote<Provider>,
        TryComputerRefComponent: PromoteRef<Promote<Provider>>,
        AsyncComputerComponent: PromoteAsync<Provider>,
        AsyncComputerRefComponent: PromoteRef<PromoteAsync<Provider>>,
        HandlerComponent: PromoteAsync<Promote<Provider>>,
        HandlerRefComponent: PromoteRef<PromoteAsync<Promote<Provider>>>,
    }
}

delegate_components! {
    /// Serves the other seven computing components from a `Computer` whose output is a `Result`
    /// with the context's error, which the fallible ones return as theirs.
    ///
    /// See
    /// [`PromoteTryComputer`](https://contextgeneric.dev/docs/reference/providers/handler/promote_try_computer).
    <Provider>
    new PromoteTryComputer<Provider> {
        TryComputerComponent: TryPromote<Provider>,
        TryComputerRefComponent: PromoteRef<TryPromote<Provider>>,
        HandlerComponent: PromoteAsync<TryPromote<Provider>>,
        HandlerRefComponent: PromoteRef<PromoteAsync<TryPromote<Provider>>>,
        [
            ComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
        ] ->
            PromoteComputer<Provider>,
    }
}

delegate_components! {
    /// Serves the eight computing components from a `Producer`, whose value they return for every
    /// input.
    ///
    /// See
    /// [`PromoteProducer`](https://contextgeneric.dev/docs/reference/providers/handler/promote_producer).
    <Provider>
    new PromoteProducer<Provider> {
        ComputerComponent: Promote<Provider>,
        [
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ] ->
            PromoteComputer<Promote<Provider>>,
    }
}

delegate_components! {
    /// Serves the eight computing components from a `Producer` whose output is a `Result` with the
    /// context's error, which the fallible ones return as theirs.
    ///
    /// See
    /// [`PromoteTryProducer`](https://contextgeneric.dev/docs/reference/providers/handler/promote_try_producer).
    <Provider>
    new PromoteTryProducer<Provider> {
        ComputerComponent: Promote<Provider>,
        [
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ] ->
            PromoteTryComputer<Promote<Provider>>,
    }
}

delegate_components! {
    /// Serves the other three async components from an `AsyncComputer`, whose output the fallible
    /// ones return as a success.
    ///
    /// See
    /// [`PromoteAsyncComputer`](https://contextgeneric.dev/docs/reference/providers/handler/promote_async_computer).
    <Provider>
    new PromoteAsyncComputer<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: Promote<Provider>,
        HandlerRefComponent: PromoteRef<Promote<Provider>>,
    }
}

delegate_components! {
    /// Serves the other three async components from an `AsyncComputer` whose output is a `Result`
    /// with the context's error, which the fallible ones return as theirs.
    ///
    /// See
    /// [`PromoteHandler`](https://contextgeneric.dev/docs/reference/providers/handler/promote_handler).
    <Provider>
    new PromoteHandler<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: TryPromote<Provider>,
        HandlerRefComponent: PromoteRef<TryPromote<Provider>>,
    }
}
