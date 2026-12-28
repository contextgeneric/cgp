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

// Over a `Computer`.
delegate_components! {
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

// Over a `Computer` whose output is a `Result` with the context's error.
delegate_components! {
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

// Over a `Producer`, which `Promote` makes a `Computer`.
delegate_components! {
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

// Over a `Producer` whose output is a `Result` with the context's error.
delegate_components! {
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

// Over an `AsyncComputer`.
delegate_components! {
    <Provider>
    new PromoteAsyncComputer<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: Promote<Provider>,
        HandlerRefComponent: PromoteRef<Promote<Provider>>,
    }
}

// Over an `AsyncComputer` whose output is a `Result` with the context's error.
delegate_components! {
    <Provider>
    new PromoteHandler<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: TryPromote<Provider>,
        HandlerRefComponent: PromoteRef<TryPromote<Provider>>,
    }
}
