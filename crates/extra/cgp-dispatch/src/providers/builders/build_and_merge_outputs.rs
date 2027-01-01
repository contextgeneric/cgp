use cgp::field::traits::{MapFields, MapType};
use cgp::prelude::*;
use cgp_handler::{ComputerComponent, HandlerComponent, TryComputerComponent};

use crate::{BuildAndMerge, BuildWithHandlers};

delegate_components! {
    /// Builds `Output` from handlers that each return a struct with some of its fields.
    ///
    /// See
    /// [`BuildAndMergeOutputs`](https://contextgeneric.dev/docs/reference/providers/dispatch/build_and_merge_outputs).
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
///
/// See
/// [`BuildAndMergeOutputs`](https://contextgeneric.dev/docs/reference/providers/dispatch/build_and_merge_outputs).
pub struct ToBuildAndMergeHandler;

impl MapType for ToBuildAndMergeHandler {
    type Map<Handler> = BuildAndMerge<Handler>;
}
