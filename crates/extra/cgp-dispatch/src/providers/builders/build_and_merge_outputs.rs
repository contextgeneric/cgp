use cgp::field::traits::{MapFields, MapType};
use cgp::prelude::*;
use cgp_handler::{ComputerComponent, HandlerComponent, TryComputerComponent};

use crate::{BuildAndMerge, BuildWithHandlers};

delegate_components! {
    <Output, Handlers: MapFields<ToBuildAndMergeHandler>>
    new BuildAndMergeOutputs<Output, Handlers> {
        [
            ComputerComponent,
            TryComputerComponent,
            HandlerComponent,
        ]:
            BuildWithHandlers<Output, Handlers::Mapped>
    }
}

/// Maps each handler to a [`BuildAndMerge`] wrapper.
pub struct ToBuildAndMergeHandler;

impl MapType for ToBuildAndMergeHandler {
    type Map<Handler> = BuildAndMerge<Handler>;
}
