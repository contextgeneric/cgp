use cgp::component::UseContext;
use cgp::prelude::*;
use cgp_handler::{
    AsyncComputerComponent, AsyncComputerRefComponent, ComputerComponent, ComputerRefComponent,
    PromoteRef, UseInputDelegate,
};

use crate::providers::matchers::to_field_handlers::{HasFieldHandlers, MapExtractFieldAndHandle};
use crate::{HandleFieldValue, MatchWithHandlers, MatchWithHandlersMut, MatchWithHandlersRef};

/// The convenience matcher that builds the per-variant handler list from an enum's variants and
/// passes each payload as a `Field` tagged with its variant name.
///
/// See
/// [`MatchWithFieldHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_field_handlers).
pub type MatchWithFieldHandlers<Provider = UseContext> =
    UseInputDelegate<MatchWithFieldHandlersInputs<Provider>>;

/// The convenience matcher that builds the per-variant handler list from an enum's own variants and
/// passes each payload to one provider as a bare value.
///
/// `UseDispatch` in `cgp::core::component` does the same for an enum that a context wires, and also
/// serves the fallible components.
///
/// See
/// [`MatchWithValueHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_value_handlers).
pub type MatchWithValueHandlers<Provider = UseContext> =
    UseInputDelegate<MatchWithFieldHandlersInputs<HandleFieldValue<Provider>>>;

/// Matches a borrowed value with field handlers.
///
/// `PromoteRef<MatchWithFieldHandlersRef<Provider>>` serves the components that take a reference.
///
/// See
/// [`MatchWithFieldHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_field_handlers).
pub struct MatchWithFieldHandlersRef<Provider = UseContext>(pub PhantomData<Provider>);

/// Matches a borrowed value with value handlers.
///
/// See
/// [`MatchWithValueHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_value_handlers).
pub struct MatchWithValueHandlersRef<Provider = UseContext>(pub PhantomData<Provider>);

/// Matches a mutably borrowed value with value handlers.
///
/// See
/// [`MatchWithValueHandlers`](https://contextgeneric.dev/docs/reference/providers/dispatch/match_with_value_handlers).
pub struct MatchWithValueHandlersMut<Provider = UseContext>(pub PhantomData<Provider>);

delegate_components! {
    <Provider>
    MatchWithFieldHandlersRef<Provider> {
        [
            ComputerComponent,
            AsyncComputerComponent,
        ]:
            UseInputDelegate<MatchWithFieldHandlersInputsRef<Provider>>,
    }
}

delegate_components! {
    <Provider>
    MatchWithValueHandlersRef<Provider> {
        [
            ComputerComponent,
            AsyncComputerComponent,
        ]:
            UseInputDelegate<MatchWithFieldHandlersInputsRef<HandleFieldValue<Provider>>>,
        [
            ComputerRefComponent,
            AsyncComputerRefComponent,
        ]:
            PromoteRef<UseInputDelegate<MatchWithFieldHandlersInputsRef<HandleFieldValue<PromoteRef<Provider>>>>>,
    }
}

delegate_components! {
    <Provider>
    MatchWithValueHandlersMut<Provider> {
        [
            ComputerComponent,
            AsyncComputerComponent,
        ]:
            UseInputDelegate<MatchWithFieldHandlersInputsMut<HandleFieldValue<Provider>>>,
    }
}

delegate_components! {
    <Input: HasFieldHandlers<MapExtractFieldAndHandle<Provider>>, Provider>
    new MatchWithFieldHandlersInputs<Provider> {
        Input: MatchWithHandlers<Input::Handlers>
    }
}

delegate_components! {
    <Input: HasFieldHandlers<MapExtractFieldAndHandle<Provider>>, Provider>
    new MatchWithFieldHandlersInputsRef<Provider> {
        <'a> &'a Input:
            MatchWithHandlersRef<Input::Handlers>,
    }
}

delegate_components! {
    <Input: HasFieldHandlers<MapExtractFieldAndHandle<Provider>>, Provider>
    new MatchWithFieldHandlersInputsMut<Provider> {
        <'a> &'a mut Input:
            MatchWithHandlersMut<Input::Handlers>
    }
}
